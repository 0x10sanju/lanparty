use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Wrap},
};

use crate::{
    state::ui::UiState,
    ui::{
        layout::{MIN_HEIGHT, MIN_WIDTH, extent},
        widgets::{border_style, description_style, text_style},
    },
};

/// Returns `true` when the terminal is too small and renders a notice matching
/// the rest of the UI.
pub fn draw_too_small_if_needed(frame: &mut Frame, ui_state: &UiState) -> bool {
    let area = frame.area();
    if area.width >= MIN_WIDTH && area.height >= MIN_HEIGHT {
        return false;
    }

    let colors = ui_state.theme.colors();

    // Paint the theme background across the whole frame first.
    frame.render_widget(
        Block::new().style(Style::default().bg(colors.background).fg(colors.text)),
        area,
    );

    let banner_style = Style::default()
        .fg(colors.banner)
        .add_modifier(Modifier::BOLD);

    let lines = vec![
        Line::from(vec![
            Span::styled("» ", banner_style),
            Span::styled("Terminal size too small", banner_style),
            Span::styled(" «", banner_style),
        ]),
        Line::from(""),
        Line::from(format!(
            "Current: {}x{}   Minimum required: {}x{}",
            area.width, area.height, MIN_WIDTH, MIN_HEIGHT
        ))
        .style(text_style(ui_state)),
        Line::from(""),
        Line::from("Resize the window or press q to quit").style(description_style(ui_state)),
    ];

    let box_width = extent(area.width, 60, 30, 64);
    let box_height = extent(area.height, 40, 5, 9);

    let [vertical_band] = Layout::vertical([Constraint::Length(box_height)])
        .flex(Flex::Center)
        .areas(area);

    let [card_area] = Layout::horizontal([Constraint::Length(box_width)])
        .flex(Flex::Center)
        .areas(vertical_band);

    let card = Block::bordered()
        .title(Line::from(" LANParty ").style(text_style(ui_state)))
        .border_type(BorderType::Double)
        .border_style(border_style(ui_state));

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
