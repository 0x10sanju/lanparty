use ratatui::{Frame, layout::Rect, style::Style, widgets::Block};

use crate::state::ui::UiState;

pub fn draw_chat(frame: &mut Frame, inner: Rect, ui_state: &UiState) {
    frame.render_widget(
        Block::new().style(Style::default().bg(ui_state.theme.colors().background)),
        inner,
    );
}
