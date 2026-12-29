use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::{
    app::core::App,
    state::ui::{DirectChatScreen, GroupChatMode, HomeOptions, InChat, InputMode},
    ui::{
        direct_chat::{menu as dc_menu, selector as dc_selector},
        file_transfer::menu as ft_menu,
        group_chat::menu as gc_menu,
        profile::menu as profile_menu,
        profile::username::MAX_USERNAME_LEN,
        themes::menu as themes_menu,
    },
};

impl App {
    pub fn handle_submenu_key(&mut self, key_event: KeyEvent) {
        if let Some(mode) = self.ui_state.input_mode {
            match mode {
                InputMode::DirectChat => match key_event.code {
                    KeyCode::Char(c)
                        if (c.is_ascii_digit() || c == '.') && self.ui_state.input.len() < 15 =>
                    {
                        self.ui_state.input.push(c);
                    }
                    KeyCode::Backspace => {
                        self.ui_state.input.pop();
                    }
                    KeyCode::Enter | KeyCode::Right => {
                        if self.ui_state.input.parse::<std::net::Ipv4Addr>().is_ok() {
                            self.ui_state.input.clear();
                            self.ui_state.input_mode = None;
                            self.ui_state.submenu_selected = None;
                            self.ui_state.in_submenu = false;
                            self.ui_state.in_chat = Some(InChat::Direct);
                        }
                    }
                    KeyCode::Esc => {
                        self.ui_state.input.clear();
                        self.ui_state.input_mode = None;
                        self.ui_state.submenu_selected = None;
                    }
                    _ => {}
                },
                InputMode::GroupChat => match key_event.code {
                    KeyCode::Char(c)
                        if (c.is_ascii_digit() || c == '.') && self.ui_state.input.len() < 15 =>
                    {
                        self.ui_state.input.push(c);
                    }
                    KeyCode::Backspace => {
                        self.ui_state.input.pop();
                    }
                    KeyCode::Enter | KeyCode::Right => {
                        if let Ok(ip) = self.ui_state.input.parse::<std::net::Ipv4Addr>() {
                            self.gc_client_state.host_decided = true;
                            self.gc_client_state.host_ip = Some(ip);
                            self.ui_state.input.clear();
                            self.ui_state.input_mode = None;
                        }
                    }
                    KeyCode::Esc => {
                        self.ui_state.input.clear();
                        self.ui_state.input_mode = None;
                    }
                    _ => {}
                },
                InputMode::ChangeUsername => match key_event.code {
                    KeyCode::Char(c)
                        if (c.is_ascii_alphanumeric() || matches!(c, '@' | '-' | '_'))
                            && self.ui_state.username.len() < MAX_USERNAME_LEN =>
                    {
                        self.ui_state.username.push(c);
                    }
                    KeyCode::Backspace => {
                        self.ui_state.username.pop();
                    }
                    KeyCode::Enter | KeyCode::Right => {
                        if self.ui_state.username.len() >= 3 {
                            self.ui_state.input_mode = None;
                            self.ui_state.previous_text.clear();
                            self.ui_state.submenu_selected = None;
                        }
                    }
                    KeyCode::Esc => {
                        self.ui_state.username = std::mem::take(&mut self.ui_state.previous_text);
                        self.ui_state.input_mode = None;
                        self.ui_state.submenu_selected = None;
                    }
                    _ => {}
                },
            }
        } else {
            if self.ui_state.home_state == HomeOptions::GroupChat
                && self.ui_state.group_chat_notice.is_some()
            {
                if matches!(key_event.code, KeyCode::Enter | KeyCode::Esc) {
                    self.ui_state.group_chat_notice = None;
                }
                return;
            }
            match key_event.code {
                KeyCode::Enter | KeyCode::Right => {
                    self.ui_state.submenu_selected = self.ui_state.submenu_hovered;
                }
                KeyCode::Left | KeyCode::Char('q') | KeyCode::Esc => {
                    if self.ui_state.home_state == HomeOptions::DirectChat
                        && self.ui_state.dc_screen == DirectChatScreen::Lan
                        && self.ui_state.input_mode.is_none()
                    {
                        self.ui_state.dc_screen = DirectChatScreen::Selector;
                        self.ui_state.submenu_hovered = Some(0);
                        self.ui_state.submenu_selected = None;
                    } else {
                        self.ui_state.group_chat_notice = None;
                        self.ui_state.in_home = true;
                        self.ui_state.in_submenu = false;
                        self.ui_state.submenu_hovered = Some(0);
                        self.ui_state.submenu_selected = None;
                    }
                }
                KeyCode::Up => {
                    if let Some(n) = self.ui_state.submenu_hovered
                        && n > 0
                    {
                        self.ui_state.submenu_hovered = Some(n - 1);
                    }
                }
                KeyCode::Down => {
                    let max_idx = match self.ui_state.home_state {
                        HomeOptions::DirectChat => match self.ui_state.dc_screen {
                            DirectChatScreen::Selector => {
                                dc_selector::DIRECT_CHAT_SELECTOR_MAX_INDEX
                            }
                            DirectChatScreen::Lan => dc_menu::DIRECT_CHAT_MODES_MAX_INDEX,
                        },
                        HomeOptions::GroupChat => gc_menu::GROUP_CHAT_MODES_MAX_INDEX,
                        HomeOptions::FileTransfer => ft_menu::FILE_TRANSFER_OPTIONS_MAX_INDEX,
                        HomeOptions::Profile => profile_menu::PROFILE_OPTIONS_MAX_INDEX,
                        HomeOptions::Themes => themes_menu::THEME_OPTIONS_MAX_INDEX,
                    };
                    if let Some(n) = self.ui_state.submenu_hovered
                        && n < max_idx
                    {
                        self.ui_state.submenu_hovered = Some(n + 1);
                    }
                }
                _ => {}
            }

            if let Some(n) = self.ui_state.submenu_selected.take() {
                match self.ui_state.home_state {
                    HomeOptions::DirectChat => match self.ui_state.dc_screen {
                        DirectChatScreen::Selector => match n {
                            0 => {
                                self.ui_state.dc_screen = DirectChatScreen::Lan;
                                self.ui_state.submenu_hovered = Some(0);
                                self.ui_state.submenu_selected = None;
                            }
                            1 => {}
                            2 => {
                                self.ui_state.in_home = true;
                                self.ui_state.in_submenu = false;
                                self.ui_state.submenu_hovered = Some(0);
                            }
                            _ => {}
                        },
                        DirectChatScreen::Lan => match n {
                            0 => {
                                self.ui_state.input.clear();
                                self.ui_state.input_mode = Some(InputMode::DirectChat);
                            }
                            1 => {
                                self.ui_state.dc_screen = DirectChatScreen::Selector;
                                self.ui_state.submenu_hovered = Some(0);
                                self.ui_state.submenu_selected = None;
                            }
                            _ => {}
                        },
                    },
                    HomeOptions::GroupChat => match n {
                        0 => {
                            self.ui_state.in_chat = Some(InChat::Group);
                            self.ui_state.gc_mode = Some(GroupChatMode::Client);
                            self.ui_state.in_submenu = false;
                        }
                        1 => {
                            self.ui_state.in_chat = Some(InChat::Group);
                            self.ui_state.gc_mode = Some(GroupChatMode::Host);
                            self.ui_state.in_submenu = false;
                        }
                        2 => {
                            self.ui_state.in_home = true;
                            self.ui_state.in_submenu = false;
                            self.ui_state.submenu_hovered = Some(0);
                        }
                        _ => {}
                    },
                    HomeOptions::FileTransfer => {
                        if n == 2 {
                            self.ui_state.in_home = true;
                            self.ui_state.in_submenu = false;
                            self.ui_state.submenu_hovered = Some(0);
                        }
                    }
                    HomeOptions::Profile => match n {
                        0 => {
                            self.ui_state.previous_text = self.ui_state.username.clone();
                            self.ui_state.username.clear();
                            self.ui_state.input_mode = Some(InputMode::ChangeUsername);
                        }
                        1 => {
                            self.ui_state.in_home = true;
                            self.ui_state.in_submenu = false;
                            self.ui_state.submenu_hovered = Some(0);
                        }
                        _ => {}
                    },
                    HomeOptions::Themes => match n {
                        0 => self.ui_state.theme = crate::themes::Theme::Dark,
                        1 => self.ui_state.theme = crate::themes::Theme::Light,
                        2 => self.ui_state.theme = crate::themes::Theme::TrueBlack,
                        3 => {
                            self.ui_state.in_home = true;
                            self.ui_state.in_submenu = false;
                            self.ui_state.submenu_hovered = Some(0);
                        }
                        _ => {}
                    },
                }
            }
        }
    }
}
