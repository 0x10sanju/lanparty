use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::{
    app::core::App,
    state::ui::{DirectChatScreen, HomeOptions, InChat},
};

impl App {
    pub fn handle_key(&mut self, key_event: KeyEvent) {
        if self.ui_state.in_home {
            self.handle_home_key(key_event);
        } else if self.ui_state.in_submenu {
            self.handle_submenu_key(key_event);
        } else if self.ui_state.in_chat == Some(InChat::Group) {
            self.handle_chat_key(key_event);
        } else if self.ui_state.in_chat == Some(InChat::Direct) {
            match key_event.code {
                KeyCode::Esc | KeyCode::Left | KeyCode::Char('q') => {
                    self.ui_state.in_chat = None;
                    self.ui_state.in_submenu = true;
                    self.ui_state.in_home = false;
                    self.ui_state.home_state = HomeOptions::DirectChat;
                    self.ui_state.dc_screen = DirectChatScreen::Lan;
                    self.ui_state.submenu_hovered = Some(0);
                    self.ui_state.submenu_selected = None;
                }
                _ => {}
            }
        }
    }
}
