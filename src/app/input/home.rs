use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::{
    app::core::App,
    state::ui::{DirectChatScreen, HomeOptions},
    ui::home,
};

impl App {
    pub fn handle_home_key(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Enter | KeyCode::Right => {
                self.ui_state.home_selected = self.ui_state.home_hovered;
            }
            KeyCode::Up => {
                if let Some(n) = self.ui_state.home_hovered
                    && n > 0
                {
                    self.ui_state.home_hovered = Some(n - 1);
                }
            }
            KeyCode::Down => {
                if let Some(n) = self.ui_state.home_hovered
                    && n < home::HOME_OPTIONS_MAX_INDEX
                {
                    self.ui_state.home_hovered = Some(n + 1);
                }
            }
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            _ => {}
        }

        if let Some(n) = self.ui_state.home_selected.take() {
            match n {
                0..=4 => {
                    self.ui_state.in_home = false;
                    self.ui_state.in_submenu = true;
                    self.ui_state.submenu_hovered = Some(0);
                    self.ui_state.home_state = match n {
                        0 => HomeOptions::DirectChat,
                        1 => HomeOptions::GroupChat,
                        2 => HomeOptions::FileTransfer,
                        3 => HomeOptions::Profile,
                        _ => HomeOptions::Themes,
                    };
                    if n == 0 {
                        self.ui_state.dc_screen = DirectChatScreen::Selector;
                    }
                }
                5 => self.should_quit = true,
                _ => {}
            }
        }
    }
}
