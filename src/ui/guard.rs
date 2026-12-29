use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::state::ui::UiState;

pub const MIN_WIDTH: u16 = 140;
pub const MIN_HEIGHT: u16 = 40;

/// Returns `true` when the terminal is too small and renders a `btop`-style notice.
pub fn draw_too_small_if_needed(frame: &mut Frame, ui_state: &UiState) -> bool {
    let area = frame.area();
    if area.width >= MIN_WIDTH && area.height >= MIN_HEIGHT {
        return false;
    }

    let colors = ui_state.theme.colors();

    // Paint the theme background across the whole frame first.
    frame.render_widget(
        Block::default().style(Style::default().bg(colors.background).fg(colors.text)),
        area,
    );

    let lines = vec![
        Line::from(Span::styled(
            "Terminal size too small",
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!(
            "Current: {}x{}   Minimum required: {}x{}",
            area.width, area.height, MIN_WIDTH, MIN_HEIGHT
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Resize the window or press q to quit",
            Style::default().fg(colors.text),
        )),
    ];

    let box_width = 48u16.min(area.width.saturating_sub(2).max(1));
    let box_height = 7u16.min(area.height.saturating_sub(2).max(1));

    let [vertical_band] = Layout::vertical([Constraint::Length(box_height)])
        .flex(Flex::Center)
        .areas(area);

    let [card_area] = Layout::horizontal([Constraint::Length(box_width)])
        .flex(Flex::Center)
        .areas(vertical_band);

    let card = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(colors.selected));

    frame.render_widget(
        Paragraph::new(lines)
            .block(card)
            .style(Style::default().bg(colors.background).fg(colors.text))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        card_area,
    );

    true
}
