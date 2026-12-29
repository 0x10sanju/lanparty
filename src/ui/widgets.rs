use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Margin, Rect},
    style::{Modifier, Style},
    widgets::{Block, BorderType, Paragraph},
};

use crate::{
    state::ui::UiState,
    ui::layout::{MenuLayout, inset},
};

pub fn text_style(ui_state: &UiState) -> Style {
    Style::default()
        .fg(ui_state.theme.colors().text)
        .add_modifier(Modifier::BOLD)
}

pub fn description_style(ui_state: &UiState) -> Style {
    Style::default().fg(ui_state.theme.colors().text)
}

pub fn border_style(ui_state: &UiState) -> Style {
    Style::default().fg(ui_state.theme.colors().accent)
}

pub fn selected_border_style(ui_state: &UiState) -> Style {
    Style::default()
        .fg(ui_state.theme.colors().selected)
        .add_modifier(Modifier::BOLD)
}

/// Clips a banner to the available width, preserving its leading shape.
fn fit_banner(banner: &str, max_width: usize) -> (String, u16) {
    let banner_width = banner
        .lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);

    let width = banner_width.min(max_width);
    let fitted = if banner_width > max_width {
        banner
            .lines()
            .map(|line| line.chars().take(width).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        banner.to_string()
    };

    (fitted, width as u16)
}

/// Draws an ASCII banner centered in `area`, clipped to fit the terminal.
pub fn draw_banner(frame: &mut Frame, area: Rect, banner: &str, ui_state: &UiState) {
    let inner = area.inner(Margin {
        horizontal: inset(area.width, 1, 1),
        vertical: inset(area.height, 10, 1),
    });

    let (fitted, width) = fit_banner(banner, inner.width as usize);
    let [banner_area] = Layout::horizontal([Constraint::Length(width)])
        .flex(Flex::Center)
        .areas(inner);

    frame.render_widget(
        Paragraph::new(fitted)
            .style(Style::default().fg(ui_state.theme.colors().banner))
            .alignment(Alignment::Center),
        banner_area,
    );
}

/// Draws the framed home banner, keeping the double border and banner height
/// proportional to the terminal.
pub fn draw_framed_banner(frame: &mut Frame, area: Rect, banner: &str, ui_state: &UiState) {
    let colors = ui_state.theme.colors();
    let area = area.inner(Margin {
        horizontal: inset(area.width, 1, 1),
        vertical: 0,
    });

    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(border_style(ui_state));

    frame.render_widget(block.clone(), area);

    let inner = block.inner(area);
    let (fitted, width) = fit_banner(banner, inner.width as usize);
    let banner_lines = fitted.lines().count() as u16;
    let height = banner_lines.min(inner.height);
    let lines = fitted
        .lines()
        .take(height as usize)
        .collect::<Vec<_>>()
        .join("\n");

    let [banner_area] = Layout::horizontal([Constraint::Length(width)])
        .flex(Flex::Center)
        .areas(inner);

    let [banner_area] = Layout::vertical([Constraint::Length(height)])
        .flex(Flex::Center)
        .areas(banner_area);

    frame.render_widget(
        Paragraph::new(lines).style(Style::default().fg(colors.banner)),
        banner_area,
    );
}

/// Draws a centered bordered box with its contents.
pub fn draw_box(
    frame: &mut Frame,
    area: Rect,
    height: u16,
    width: u16,
    text: &str,
    ui_state: &UiState,
) {
    let [row] = Layout::vertical([Constraint::Length(height.min(area.height))])
        .flex(Flex::Center)
        .areas(area);
    let [centered] = Layout::horizontal([Constraint::Length(width.min(row.width))])
        .flex(Flex::Center)
        .areas(row);

    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(border_style(ui_state));

    frame.render_widget(block.clone(), centered);

    let inner = block.inner(centered);
    let text_height = text.lines().count().max(1) as u16;
    let [text_area] = Layout::vertical([Constraint::Length(text_height.min(inner.height))])
        .flex(Flex::Center)
        .areas(inner);

    frame.render_widget(
        Paragraph::new(text)
            .style(text_style(ui_state))
            .alignment(Alignment::Center),
        text_area,
    );
}

/// Draws one menu option: a centered bordered button with hover markers and a
/// description line underneath.
pub fn draw_option(
    frame: &mut Frame,
    area: Rect,
    label: &str,
    description: &str,
    hovered: bool,
    metrics: MenuLayout,
    ui_state: &UiState,
) {
    let [row, description_area] = Layout::vertical([
        Constraint::Length(metrics.button_height),
        Constraint::Min(1),
    ])
    .areas(area);
    let [button] = Layout::horizontal([Constraint::Length(metrics.button_width.min(row.width))])
        .flex(Flex::Center)
        .areas(row);

    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(if hovered {
            selected_border_style(ui_state)
        } else {
            border_style(ui_state)
        });

    frame.render_widget(block.clone(), button);

    let inner = block.inner(button);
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

    frame.render_widget(
        Paragraph::new(description)
            .style(description_style(ui_state))
            .alignment(Alignment::Center),
        description_area,
    );
}
