use ratatui::{style::Style, widgets::Block};

use crate::{
    app::core::App,
    state::ui::{DirectChatScreen, GroupChatMode, InChat},
    ui::{
        border,
        direct_chat::{chat as dc_chat, menu as dc_menu, selector as dc_selector},
        error_page,
        file_transfer::menu as ft_menu,
        group_chat::{client, host, menu as gc_menu, selector},
        guard, home,
        profile::menu as profile_menu,
        themes::menu as themes_menu,
    },
};

impl App {
    pub fn render(&mut self, terminal: &mut ratatui::DefaultTerminal) -> color_eyre::Result<()> {
        terminal.draw(|frame| {
            if guard::draw_too_small_if_needed(frame, &self.ui_state) {
                return;
            }
            frame.render_widget(
                Block::new().style(Style::default().bg(self.ui_state.theme.colors().background)),
                frame.area(),
            );
            let inner = border::draw_border(frame, &self.ui_state);

            if let Some(err) = &self.ui_state.error {
                error_page::draw_error_page(frame, inner, &self.ui_state, err);
            } else if self.ui_state.in_home {
                home::draw_home(frame, inner, &self.ui_state);
            } else if self.ui_state.in_submenu
                && let Some(n) = self.ui_state.home_hovered
            {
                let direct_selector =
                    n == 0 && self.ui_state.dc_screen == DirectChatScreen::Selector;
                if direct_selector {
                    home::draw_home(frame, inner, &self.ui_state);
                }
                match n {
                    0 => match self.ui_state.dc_screen {
                        DirectChatScreen::Selector => {
                            dc_selector::draw_direct_chat_selector(frame, inner, &self.ui_state)
                        }
                        DirectChatScreen::Lan => {
                            dc_menu::draw_direct_chat_modes_menu(frame, inner, &self.ui_state)
                        }
                    },
                    1 => gc_menu::draw_group_chat_modes_menu(frame, inner, &self.ui_state),
                    2 => ft_menu::draw_file_transfer_menu(frame, inner, &self.ui_state),
                    3 => profile_menu::draw_profile_menu(frame, inner, &self.ui_state),
                    4 => themes_menu::draw_themes_menu(frame, inner, &self.ui_state),
                    _ => {}
                }
            } else if let Some(mode) = self.ui_state.in_chat {
                match mode {
                    InChat::Direct => dc_chat::draw_chat(frame, inner, &self.ui_state),
                    InChat::Group => {
                        if let Some(gc_mode) = self.ui_state.gc_mode {
                            match gc_mode {
                                GroupChatMode::Client => {
                                    if !self.gc_client_state.host_decided {
                                        selector::draw_group_chat_selector(
                                            frame,
                                            inner,
                                            &self.ui_state,
                                            &self.gc_client_state,
                                        );
                                    } else {
                                        client::draw_client(
                                            frame,
                                            inner,
                                            &mut self.ui_state,
                                            &self.gc_client_state,
                                        );
                                    }
                                }
                                GroupChatMode::Host => host::draw_host(
                                    frame,
                                    inner,
                                    &mut self.ui_state,
                                    &self.gc_host_state,
                                ),
                            }
                        }
                    }
                }
            }
        })?;
        Ok(())
    }
}
