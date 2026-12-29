#![allow(unused)]

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::{Arc, atomic::AtomicBool},
    time::Duration,
};

use color_eyre::Result;
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyModifiers},
    style::Style,
    widgets::Block,
};
use tokio::{net::TcpListener, sync::mpsc, time::sleep};

use crate::{
    network::{
        connection,
        discovery::{self, DiscoveredHost},
        network_info::NetworkInfo,
        protocol::{HostPacket, PORT},
    },
    state::{
        direct_chat::DirectChatState,
        group_chat::{
            GroupChatClientState, GroupChatHostState, apply_host_packet_to_client,
            apply_host_packet_to_host,
        },
        ui::{GroupChatMode, HomeOptions, InChat, InputMode, UiState},
    },
    system::username::MAX_USERNAME_LEN,
    ui::{
        border,
        direct_chat::{chat as dc_chat, menu as dc_menu},
        error_page,
        file_transfer::menu as ft_menu,
        group_chat::{client, host, menu as gc_menu, selector},
        guard, home,
        profile::menu as profile_menu,
        themes::menu as themes_menu,
    },
};

mod network;
mod state;
mod system;
pub mod themes;
mod ui;

struct GroupSessionHandles {
    events_rx: mpsc::Receiver<HostPacket>,
    outgoing_tx: mpsc::Sender<String>,
    beacon_open: Option<Arc<AtomicBool>>,
}

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();

    let mut ui_state = UiState::new();
    let mut direct_chat_state = DirectChatState::new();
    let mut gc_host_state = GroupChatHostState::new();
    let mut gc_client_state = GroupChatClientState::new();

    let netinfo = match NetworkInfo::detect() {
        Ok(info) => {
            ui_state.local_ip = info.local_ipv4;
            Some(info)
        }
        Err(err) => {
            ui_state.error = Some(err);
            None
        }
    };

    let (discovered_tx, mut discovered_rx) = mpsc::channel::<DiscoveredHost>(64);
    let (net_error_tx, mut net_error_rx) = mpsc::channel::<String>(32);
    let mut discovery_started = false;

    let mut host_session: Option<GroupSessionHandles> = None;
    let mut client_session: Option<GroupSessionHandles> = None;

    let mut should_quit = false;

    while !should_quit {
        // 1. Drain background network events
        while let Ok(discovered) = discovered_rx.try_recv() {
            gc_client_state
                .discovered_hosts
                .insert(discovered.ip, discovered.hostname);
        }

        while let Ok(err_msg) = net_error_rx.try_recv() {
            ui_state.error = Some(color_eyre::eyre::eyre!(err_msg));
        }

        if let Some(session) = host_session.as_mut() {
            while let Ok(packet) = session.events_rx.try_recv() {
                apply_host_packet_to_host(&mut gc_host_state, packet);
            }
        }

        if let Some(session) = client_session.as_mut() {
            while let Ok(packet) = session.events_rx.try_recv() {
                apply_host_packet_to_client(&mut gc_client_state, packet);
            }
        }

        // 2. Render frame
        if let Err(err) = terminal.draw(|frame| {
            if guard::draw_too_small_if_needed(frame, &ui_state) {
                return;
            }
            frame.render_widget(
                Block::new().style(Style::default().bg(ui_state.theme.colors().background)),
                frame.area(),
            );
            let inner = border::draw_border(frame, &ui_state);

            if let Some(err) = &ui_state.error {
                error_page::draw_error_page(frame, inner, &ui_state, err);
            } else if ui_state.in_home {
                home::draw_home(frame, inner, &ui_state);
            } else if ui_state.in_submenu
                && let Some(n) = ui_state.home_hovered
            {
                match n {
                    0 => dc_menu::draw_private_chat_modes_menu(frame, inner, &ui_state),
                    1 => gc_menu::draw_group_chat_modes_menu(frame, inner, &ui_state),
                    2 => ft_menu::draw_file_transfer_menu(frame, inner, &ui_state),
                    3 => profile_menu::draw_profile_menu(frame, inner, &ui_state),
                    4 => themes_menu::draw_themes_menu(frame, inner, &ui_state),
                    _ => {}
                }
            } else if let Some(mode) = ui_state.in_chat {
                match mode {
                    InChat::Private => dc_chat::draw_host(frame, inner),
                    InChat::Group => {
                        if let Some(gc_mode) = ui_state.gc_mode {
                            match gc_mode {
                                GroupChatMode::Client => {
                                    if !gc_client_state.host_decided {
                                        selector::draw_group_chat_selector(
                                            frame,
                                            inner,
                                            &ui_state,
                                            &gc_client_state,
                                        );
                                    } else {
                                        client::draw_client(
                                            frame,
                                            inner,
                                            &mut ui_state,
                                            &gc_client_state,
                                        );
                                    }
                                }
                                GroupChatMode::Host => {
                                    host::draw_host(frame, inner, &mut ui_state, &gc_host_state)
                                }
                            }
                        }
                    }
                }
            }
        }) {
            ui_state.error = Some(err.into());
            break;
        }

        // 3. Start async group-chat tasks when entering modes
        if ui_state.error.is_none()
            && ui_state.in_chat == Some(InChat::Group)
            && let Some(gc_mode) = ui_state.gc_mode
        {
            match gc_mode {
                GroupChatMode::Host => {
                    if !gc_host_state.ran_once
                        && let Some(info) = netinfo.clone()
                    {
                        gc_host_state.ran_once = true;

                        let (events_tx, events_rx) =
                            mpsc::channel::<HostPacket>(connection::CHANNEL_CAPACITY);
                        let (outgoing_tx, outgoing_rx) =
                            mpsc::channel::<String>(connection::CHANNEL_CAPACITY);
                        let beacon_open = Arc::new(AtomicBool::new(true));

                        let username = ui_state.username.clone();
                        let beacon_info = info.clone();
                        let beacon_flag = beacon_open.clone();
                        let beacon_name = username.clone();
                        let beacon_err = net_error_tx.clone();
                        tokio::spawn(async move {
                            if let Err(err) =
                                discovery::broadcast_beacon(beacon_info, beacon_name, beacon_flag)
                                    .await
                            {
                                let _ = beacon_err.send(format!("Beacon error: {err}")).await;
                            }
                        });

                        let host_err = net_error_tx.clone();
                        tokio::spawn(async move {
                            match TcpListener::bind((info.local_ipv4, PORT)).await {
                                Ok(listener) => {
                                    if let Err(err) = connection::host(
                                        listener,
                                        info.local_ipv4,
                                        username,
                                        events_tx,
                                        outgoing_rx,
                                    )
                                    .await
                                    {
                                        let _ = host_err.send(format!("Host error: {err}")).await;
                                    }
                                }
                                Err(err) => {
                                    let _ = host_err.send(format!("Bind error: {err}")).await;
                                }
                            }
                        });

                        host_session = Some(GroupSessionHandles {
                            events_rx,
                            outgoing_tx,
                            beacon_open: Some(beacon_open),
                        });
                    }
                }
                GroupChatMode::Client => {
                    if !discovery_started && let Some(info) = netinfo.clone() {
                        discovery_started = true;
                        let tx = discovered_tx.clone();
                        let err_tx = net_error_tx.clone();
                        tokio::spawn(async move {
                            match discovery::bind_discovery_port().await {
                                Ok(socket) => loop {
                                    match discovery::discover_host(&socket, info.clone()).await {
                                        Ok(host_info) => {
                                            if tx.send(host_info).await.is_err() {
                                                break;
                                            }
                                        }
                                        Err(err) => {
                                            let _ = err_tx
                                                .send(format!("Discovery error: {err}"))
                                                .await;
                                            break;
                                        }
                                    }
                                },
                                Err(err) => {
                                    let _ =
                                        err_tx.send(format!("Discovery bind error: {err}")).await;
                                }
                            }
                        });
                    }

                    if gc_client_state.host_decided
                        && !gc_client_state.connected
                        && let Some(ip) = gc_client_state.host_ip
                    {
                        gc_client_state.connected = true;

                        let (events_tx, events_rx) =
                            mpsc::channel::<HostPacket>(connection::CHANNEL_CAPACITY);
                        let (outgoing_tx, outgoing_rx) =
                            mpsc::channel::<String>(connection::CHANNEL_CAPACITY);

                        let addr = SocketAddr::new(IpAddr::V4(ip), PORT);
                        let username = ui_state.username.clone();
                        let join_err = net_error_tx.clone();

                        tokio::spawn(async move {
                            if let Err(err) =
                                connection::join(addr, username, events_tx, outgoing_rx).await
                            {
                                let _ = join_err.send(format!("Join error: {err}")).await;
                            }
                        });

                        client_session = Some(GroupSessionHandles {
                            events_rx,
                            outgoing_tx,
                            beacon_open: None,
                        });
                    }
                }
            }
        }

        // 4. Single non-blocking input poll per tick
        if event::poll(Duration::from_millis(16)).unwrap_or(false)
            && let Event::Key(key_event) = event::read()?
        {
            if ui_state.error.is_some() {
                should_quit = true;
                continue;
            }

            if key_event.code == KeyCode::Char('c') && key_event.modifiers == KeyModifiers::CONTROL
            {
                should_quit = true;
                continue;
            }

            if ui_state.in_home {
                match key_event.code {
                    KeyCode::Enter | KeyCode::Right => {
                        ui_state.home_selected = ui_state.home_hovered;
                    }
                    KeyCode::Up => {
                        if let Some(n) = ui_state.home_hovered
                            && n > 0
                        {
                            ui_state.home_hovered = Some(n - 1);
                        }
                    }
                    KeyCode::Down => {
                        if let Some(n) = ui_state.home_hovered
                            && n < home::HOME_OPTIONS_MAX_INDEX
                        {
                            ui_state.home_hovered = Some(n + 1);
                        }
                    }
                    KeyCode::Char('q') | KeyCode::Esc => should_quit = true,
                    _ => {}
                }

                if let Some(n) = ui_state.home_selected.take() {
                    match n {
                        0..=4 => {
                            ui_state.in_home = false;
                            ui_state.in_submenu = true;
                            ui_state.home_state = match n {
                                0 => HomeOptions::PrivateChat,
                                1 => HomeOptions::GroupChat,
                                2 => HomeOptions::FileTransfer,
                                3 => HomeOptions::Profile,
                                _ => HomeOptions::Themes,
                            };
                        }
                        5 => should_quit = true,
                        _ => {}
                    }
                }
            } else if ui_state.in_submenu {
                if let Some(mode) = ui_state.input_mode {
                    match mode {
                        InputMode::PrivateChat => match key_event.code {
                            KeyCode::Char(c)
                                if (c.is_ascii_digit() || c == '.')
                                    && ui_state.input.len() < 15 =>
                            {
                                ui_state.input.push(c);
                            }
                            KeyCode::Backspace => {
                                ui_state.input.pop();
                            }
                            KeyCode::Enter | KeyCode::Right => {
                                if let Ok(ip) = ui_state.input.parse::<Ipv4Addr>() {
                                    direct_chat_state.connected_user_ip = Some(ip);
                                    ui_state.input.clear();
                                    ui_state.input_mode = None;
                                    ui_state.submenu_selected = None;
                                    ui_state.in_submenu = false;
                                    ui_state.in_chat = Some(InChat::Private);
                                }
                            }
                            KeyCode::Esc => {
                                ui_state.input.clear();
                                ui_state.input_mode = None;
                                ui_state.submenu_selected = None;
                            }
                            _ => {}
                        },
                        InputMode::GroupChat => match key_event.code {
                            KeyCode::Char(c)
                                if (c.is_ascii_digit() || c == '.')
                                    && ui_state.input.len() < 15 =>
                            {
                                ui_state.input.push(c);
                            }
                            KeyCode::Backspace => {
                                ui_state.input.pop();
                            }
                            KeyCode::Enter | KeyCode::Right => {
                                if let Ok(ip) = ui_state.input.parse::<Ipv4Addr>() {
                                    gc_client_state.host_decided = true;
                                    gc_client_state.host_ip = Some(ip);
                                    ui_state.input.clear();
                                    ui_state.input_mode = None;
                                }
                            }
                            KeyCode::Esc => {
                                ui_state.input.clear();
                                ui_state.input_mode = None;
                            }
                            _ => {}
                        },
                        InputMode::ChangeUsername => match key_event.code {
                            KeyCode::Char(c)
                                if (c.is_ascii_alphanumeric() || matches!(c, '@' | '-' | '_'))
                                    && ui_state.username.len() < MAX_USERNAME_LEN =>
                            {
                                ui_state.username.push(c);
                            }
                            KeyCode::Backspace => {
                                ui_state.username.pop();
                            }
                            KeyCode::Enter | KeyCode::Right => {
                                if ui_state.username.len() >= 3 {
                                    ui_state.input_mode = None;
                                    ui_state.previous_text.clear();
                                    ui_state.submenu_selected = None;
                                }
                            }
                            KeyCode::Esc => {
                                ui_state.username = std::mem::take(&mut ui_state.previous_text);
                                ui_state.input_mode = None;
                                ui_state.submenu_selected = None;
                            }
                            _ => {}
                        },
                    }
                } else {
                    match key_event.code {
                        KeyCode::Enter | KeyCode::Right => {
                            ui_state.submenu_selected = ui_state.submenu_hovered;
                        }
                        KeyCode::Left | KeyCode::Char('q') | KeyCode::Esc => {
                            ui_state.in_home = true;
                            ui_state.in_submenu = false;
                            ui_state.submenu_hovered = Some(0);
                            ui_state.submenu_selected = None;
                        }
                        KeyCode::Up => {
                            if let Some(n) = ui_state.submenu_hovered
                                && n > 0
                            {
                                ui_state.submenu_hovered = Some(n - 1);
                            }
                        }
                        KeyCode::Down => {
                            let max_idx = match ui_state.home_state {
                                HomeOptions::PrivateChat => dc_menu::PRIVATE_CHAT_MODES_MAX_INDEX,
                                HomeOptions::GroupChat => gc_menu::GROUP_CHAT_MODES_MAX_INDEX,
                                HomeOptions::FileTransfer => {
                                    ft_menu::FILE_TRANSFER_OPTIONS_MAX_INDEX
                                }
                                HomeOptions::Profile => profile_menu::PROFILE_OPTIONS_MAX_INDEX,
                                HomeOptions::Themes => themes_menu::THEME_OPTIONS_MAX_INDEX,
                            };
                            if let Some(n) = ui_state.submenu_hovered
                                && n < max_idx
                            {
                                ui_state.submenu_hovered = Some(n + 1);
                            }
                        }
                        _ => {}
                    }

                    if let Some(n) = ui_state.submenu_selected.take() {
                        match ui_state.home_state {
                            HomeOptions::PrivateChat => match n {
                                0 => {
                                    ui_state.input.clear();
                                    ui_state.input_mode = Some(InputMode::PrivateChat);
                                }
                                1 => {
                                    ui_state.in_home = true;
                                    ui_state.in_submenu = false;
                                    ui_state.submenu_hovered = Some(0);
                                }
                                _ => {}
                            },
                            HomeOptions::GroupChat => match n {
                                0 => {
                                    ui_state.in_chat = Some(InChat::Group);
                                    ui_state.gc_mode = Some(GroupChatMode::Client);
                                    ui_state.in_submenu = false;
                                }
                                1 => {
                                    ui_state.in_chat = Some(InChat::Group);
                                    ui_state.gc_mode = Some(GroupChatMode::Host);
                                    ui_state.in_submenu = false;
                                }
                                2 => {
                                    ui_state.in_home = true;
                                    ui_state.in_submenu = false;
                                    ui_state.submenu_hovered = Some(0);
                                }
                                _ => {}
                            },
                            HomeOptions::FileTransfer => {
                                if n == 2 {
                                    ui_state.in_home = true;
                                    ui_state.in_submenu = false;
                                    ui_state.submenu_hovered = Some(0);
                                }
                            }
                            HomeOptions::Profile => match n {
                                0 => {
                                    ui_state.previous_text = ui_state.username.clone();
                                    ui_state.username.clear();
                                    ui_state.input_mode = Some(InputMode::ChangeUsername);
                                }
                                1 => {
                                    ui_state.in_home = true;
                                    ui_state.in_submenu = false;
                                    ui_state.submenu_hovered = Some(0);
                                }
                                _ => {}
                            },
                            HomeOptions::Themes => match n {
                                0 => ui_state.theme = themes::Theme::Dark,
                                1 => ui_state.theme = themes::Theme::Light,
                                2 => {
                                    ui_state.in_home = true;
                                    ui_state.in_submenu = false;
                                    ui_state.submenu_hovered = Some(0);
                                }
                                _ => {}
                            },
                        }
                    }
                }
            } else if ui_state.in_chat == Some(InChat::Group)
                && let Some(gc_mode) = ui_state.gc_mode
            {
                match gc_mode {
                    GroupChatMode::Client if !gc_client_state.host_decided => {
                        if let Some(InputMode::GroupChat) = ui_state.input_mode {
                            match key_event.code {
                                KeyCode::Char(c)
                                    if (c.is_ascii_digit() || c == '.')
                                        && ui_state.input.len() < 15 =>
                                {
                                    ui_state.input.push(c);
                                }
                                KeyCode::Backspace => {
                                    ui_state.input.pop();
                                }
                                KeyCode::Enter | KeyCode::Right => {
                                    if let Ok(ip) = ui_state.input.parse::<Ipv4Addr>() {
                                        gc_client_state.host_ip = Some(ip);
                                        gc_client_state.host_decided = true;
                                        ui_state.input.clear();
                                        ui_state.input_mode = None;
                                    }
                                }
                                KeyCode::Esc => {
                                    ui_state.input.clear();
                                    ui_state.input_mode = None;
                                }
                                _ => {}
                            }
                        } else {
                            match key_event.code {
                                KeyCode::Enter => {
                                    ui_state.input = gc_client_state
                                        .discovered_hosts
                                        .keys()
                                        .next()
                                        .map(ToString::to_string)
                                        .unwrap_or_default();
                                    ui_state.input_mode = Some(InputMode::GroupChat);
                                }
                                KeyCode::Esc => should_quit = true,
                                _ => {}
                            }
                        }
                    }
                    GroupChatMode::Client => match key_event.code {
                        KeyCode::Esc => should_quit = true,
                        KeyCode::Char(c) => ui_state.input.push(c),
                        KeyCode::Backspace => {
                            ui_state.input.pop();
                        }
                        KeyCode::Enter => {
                            if !ui_state.input.is_empty()
                                && let Some(session) = client_session.as_ref()
                            {
                                let msg = std::mem::take(&mut ui_state.input);
                                let _ = session.outgoing_tx.try_send(msg);
                                ui_state.chat_at_bottom = true;
                                ui_state.chat_scroll = ui_state.chat_max_scroll;
                            }
                        }
                        KeyCode::Up => {
                            ui_state.chat_at_bottom = false;
                            ui_state.chat_scroll = ui_state.chat_scroll.saturating_sub(1);
                        }
                        KeyCode::Down => {
                            ui_state.chat_scroll = ui_state
                                .chat_scroll
                                .saturating_add(1)
                                .min(ui_state.chat_max_scroll);
                            if ui_state.chat_scroll == ui_state.chat_max_scroll {
                                ui_state.chat_at_bottom = true;
                            }
                        }
                        _ => {}
                    },
                    GroupChatMode::Host => match key_event.code {
                        KeyCode::Esc => should_quit = true,
                        KeyCode::Char(c) => ui_state.input.push(c),
                        KeyCode::Backspace => {
                            ui_state.input.pop();
                        }
                        KeyCode::Enter => {
                            if !ui_state.input.is_empty()
                                && let Some(session) = host_session.as_ref()
                            {
                                let msg = std::mem::take(&mut ui_state.input);
                                let _ = session.outgoing_tx.try_send(msg);
                                ui_state.chat_at_bottom = true;
                                ui_state.chat_scroll = ui_state.chat_max_scroll;
                            }
                        }
                        KeyCode::Up => {
                            ui_state.chat_at_bottom = false;
                            ui_state.chat_scroll = ui_state.chat_scroll.saturating_sub(1);
                        }
                        KeyCode::Down => {
                            ui_state.chat_scroll = ui_state
                                .chat_scroll
                                .saturating_add(1)
                                .min(ui_state.chat_max_scroll);
                            if ui_state.chat_scroll == ui_state.chat_max_scroll {
                                ui_state.chat_at_bottom = true;
                            }
                        }
                        _ => {}
                    },
                }
            }
        } else {
            sleep(Duration::from_millis(8)).await;
        }
    }

    drop(host_session);
    drop(client_session);
    ratatui::restore();

    if ui_state.error.is_some() {
        println!("An error occurred while rendering the terminal.");
    } else {
        println!("Bye from LAN Party!");
    }

    Ok(())
}
