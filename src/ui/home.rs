use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Margin, Rect},
    widgets::{Block, BorderType, Paragraph},
};

use crate::{
    state::ui::UiState,
    ui::{
        layout::{MenuLayout, extent, inset},
        widgets::{border_style, draw_framed_banner, selected_border_style, text_style},
    },
};

pub const HOME_OPTIONS_MAX_INDEX: usize = 5;

const HOME_OPTIONS: [&str; 6] = [
    "Direct chat",
    "Group chat",
    "File transfer",
    "Profile",
    "Themes",
    "Exit",
];

pub fn draw_home(frame: &mut Frame, area: Rect, ui_state: &UiState) {
    let banner_height = extent(area.height, 28, 9, 14);
    let [banner_area, content_area] =
        Layout::vertical([Constraint::Length(banner_height), Constraint::Min(0)]).areas(area);

    draw_framed_banner(
        frame,
        banner_area,
        include_str!("../../assets/banners/lanparty.txt"),
        ui_state,
    );
    draw_content(frame, content_area, ui_state);
}

fn draw_content(frame: &mut Frame, content_area: Rect, ui_state: &UiState) {
    let metrics = MenuLayout::new(content_area);

    let content_area = content_area.inner(Margin {
        horizontal: inset(content_area.width, 1, 1),
        vertical: 0,
    });

    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(border_style(ui_state));

    frame.render_widget(block.clone(), content_area);

    let area = block.inner(content_area);

    // Horizontal centering of the button column, slightly narrower than before.
    let [_, center, _] = Layout::horizontal([
        Constraint::Percentage(41),
        Constraint::Percentage(18),
        Constraint::Percentage(41),
    ])
    .areas(area);

    let [_, menu, _] = Layout::vertical([
        Constraint::Percentage(10),
        Constraint::Percentage(80),
        Constraint::Percentage(10),
    ])
    .areas(center);

    let spacing = extent(menu.height, 2, 0, 1);
    let button_height = ((menu.height.saturating_sub(spacing * 5)) / 6).min(metrics.button_height);

    let rows: [Rect; 6] = Layout::vertical([Constraint::Length(button_height); 6])
        .spacing(spacing)
        .flex(Flex::Center)
        .areas(menu);

    for (index, (label, row)) in HOME_OPTIONS.iter().zip(rows.iter()).enumerate() {
        draw_button(
            frame,
            *row,
            label,
            ui_state.home_hovered == Some(index),
            ui_state,
        );
    }
}

fn draw_button(frame: &mut Frame, area: Rect, label: &str, hovered: bool, ui_state: &UiState) {
    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(if hovered {
            selected_border_style(ui_state)
        } else {
            border_style(ui_state)
        });

    frame.render_widget(block.clone(), area);

    let inner = block.inner(area);
    let style = text_style(ui_state);

    frame.render_widget(
        Paragraph::new(label)
            .style(style)
            .alignment(Alignment::Center),
        inner,
    );

    if hovered {
        frame.render_widget(
            Paragraph::new("»").style(style).alignment(Alignment::Left),
            inner,
        );
        frame.render_widget(
            Paragraph::new("«").style(style).alignment(Alignment::Right),
            inner,
        );
    }
}
