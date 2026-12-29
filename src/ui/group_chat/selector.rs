use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Alignment, Constraint, Flex, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};

use crate::{
    state::{
        group_chat::{ConnectionStatus, GroupChatClientState},
        ui::UiState,
    },
    ui::{
        layout::{MenuLayout, extent},
        widgets::{border_style, description_style, draw_banner, draw_box, text_style},
    },
};

fn blend(color: Color, target: Color, t: f32) -> Color {
    match (color, target) {
        (Color::Rgb(r, g, b), Color::Rgb(tr, tg, tb)) => {
            let mix = |c: u8, tc: u8| -> u8 {
                ((c as f32 * (1.0 - t)) + (tc as f32 * t))
                    .round()
                    .clamp(0.0, 255.0) as u8
            };
            Color::Rgb(mix(r, tr), mix(g, tg), mix(b, tb))
        }
        _ => color,
    }
}

fn dim_cell(cell: &mut ratatui::buffer::Cell, theme_bg: Color) {
    match (cell.fg, cell.bg) {
        (Color::Rgb(_, _, _), Color::Rgb(_, _, _)) => {
            cell.fg = blend(cell.fg, theme_bg, 0.6);
            cell.bg = blend(cell.bg, theme_bg, 0.6);
        }
        _ => {
            cell.modifier |= Modifier::DIM;
        }
    }
}

fn darken(color: Color, amount: f32) -> Color {
    match color {
        Color::Rgb(r, g, b) => {
            let d = |c: u8| ((c as f32) * (1.0 - amount)).round().clamp(0.0, 255.0) as u8;
            Color::Rgb(d(r), d(g), d(b))
        }
        _ => color,
    }
}

fn fade_background(area: Rect, buf: &mut Buffer, popup: Rect, theme_bg: Color) {
    let shadow = Rect {
        x: popup.x.saturating_add(1),
        y: popup.y.saturating_add(1),
        width: popup.width,
        height: popup.height,
    };
    let shadow_color = darken(theme_bg, 0.35);

    for y in area.y..area.y.saturating_add(area.height) {
        for x in area.x..area.x.saturating_add(area.width) {
            if popup.contains((x, y).into()) {
                continue;
            }
            let Some(cell) = buf.cell_mut((x, y)) else {
                continue;
            };
            if shadow.contains((x, y).into()) {
                cell.set_symbol(" ");
                cell.set_style(Style::default().bg(shadow_color).fg(shadow_color));
                cell.modifier = Modifier::empty();
            } else {
                dim_cell(cell, theme_bg);
            }
        }
    }
}

struct FadeBackdrop {
    popup: Rect,
    theme_bg: Color,
}

impl ratatui::widgets::Widget for FadeBackdrop {
    fn render(self, area: Rect, buf: &mut Buffer) {
        fade_background(area, buf, self.popup, self.theme_bg);
    }
}

fn spinner(started_at: std::time::Instant) -> &'static str {
    const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let idx = (started_at.elapsed().as_millis() / 80) as usize % FRAMES.len();
    FRAMES[idx]
}

pub fn draw_group_chat_selector(
    frame: &mut Frame,
    inner: Rect,
    ui_state: &UiState,
    gc_client_state: &GroupChatClientState,
) {
    let metrics = MenuLayout::new(inner);
    let hosts_height = extent(inner.height, 35, 7, 18);
    let input_height = extent(inner.height, 8, 3, 5);

    let [_, title, _, hosts, _, input, description, _] = Layout::vertical([
        Constraint::Percentage(10),
        Constraint::Percentage(20),
        Constraint::Percentage(5),
        Constraint::Length(hosts_height),
        Constraint::Percentage(5),
        Constraint::Length(input_height),
        Constraint::Percentage(10),
        Constraint::Percentage(10),
    ])
    .areas(inner);

    draw_banner(
        frame,
        title,
        include_str!("../../../assets/banners/host_selector.txt"),
        ui_state,
    );

    let style = text_style(ui_state);
    let hosts = metrics.centered_width(hosts, metrics.box_width);

    let hosts_block = Block::bordered()
        .title(Line::from(" Found Hosts ").style(style))
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Thick)
        .border_style(border_style(ui_state));

    let hosts_inner = hosts_block.inner(hosts);
    frame.render_widget(hosts_block, hosts);

    let visible_rows = hosts_inner.height.saturating_sub(2).max(1) as usize;
    let mut host_lines = Vec::with_capacity(visible_rows);

    for (ip, username) in gc_client_state.discovered_hosts.iter().take(visible_rows) {
        host_lines.push(Line::from(format!("{username:<8} {ip}")));
    }

    while host_lines.len() < visible_rows {
        host_lines.push(Line::from("-"));
    }

    frame.render_widget(
        Paragraph::new(host_lines)
            .style(style)
            .alignment(Alignment::Center),
        hosts_inner.inner(Margin {
            horizontal: 0,
            vertical: 1.min(hosts_inner.height / 2),
        }),
    );

    let connect_ip = if ui_state.input_mode.is_some() {
        ui_state.input.clone()
    } else {
        gc_client_state
            .discovered_hosts
            .keys()
            .next()
            .map(|ip| ip.to_string())
            .unwrap_or_else(|| "-".to_string())
    };

    draw_box(
        frame,
        input,
        input_height,
        metrics.box_width,
        &connect_ip,
        ui_state,
    );

    let description_text = if ui_state.input_mode.is_some() {
        "Enter to connect    Esc to cancel"
    } else {
        "Enter twice to connect    Esc to go back"
    };

    frame.render_widget(
        Paragraph::new(description_text)
            .style(description_style(ui_state))
            .alignment(Alignment::Center),
        description,
    );

    if let Some(pending) = &gc_client_state.pending_join {
        draw_connect_popup(frame, inner, ui_state, pending);
    }
}

fn draw_connect_popup(
    frame: &mut Frame,
    area: Rect,
    ui_state: &UiState,
    pending: &crate::state::group_chat::PendingJoin,
) {
    let colors = ui_state.theme.colors();
    let popup_width = extent(area.width, 45, 30, 56).min(area.width.saturating_sub(2));
    let popup_height = 7u16.min(area.height.saturating_sub(2)).max(5);
    let [popup_v] = Layout::vertical([Constraint::Length(popup_height)])
        .flex(Flex::Center)
        .areas(area);
    let [popup] = Layout::horizontal([Constraint::Length(popup_width)])
        .flex(Flex::Center)
        .areas(popup_v);

    frame.render_widget(
        FadeBackdrop {
            popup,
            theme_bg: colors.background,
        },
        area,
    );
    frame.render_widget(Clear, popup);

    let block = Block::bordered()
        .title(
            Line::from(" Connecting ").style(
                Style::default()
                    .fg(colors.text)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Double)
        .border_style(border_style(ui_state))
        .style(Style::default().bg(colors.background).fg(colors.text));
    let inner = block.inner(popup);
    frame.render_widget(block, popup);

    let (message, hint) = match &pending.status {
        ConnectionStatus::Connecting => (
            Line::from(vec![
                Span::styled(
                    format!("{} ", spinner(pending.started_at)),
                    Style::default()
                        .fg(colors.selected)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("Connecting to {}...", pending.ip),
                    Style::default().fg(colors.text),
                ),
            ]),
            "Esc to cancel",
        ),
        ConnectionStatus::Failed(msg) => (
            Line::from(Span::styled(
                msg.clone(),
                Style::default()
                    .fg(colors.text)
                    .add_modifier(Modifier::BOLD),
            )),
            "Enter or Esc to close",
        ),
    };

    let [_, msg_area, gap, hint_area, _] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(inner);

    frame.render_widget(
        Paragraph::new(message).alignment(Alignment::Center),
        msg_area,
    );
    frame.render_widget(Paragraph::new(""), gap);
    frame.render_widget(
        Paragraph::new(hint)
            .style(Style::default().fg(colors.accent))
            .alignment(Alignment::Center),
        hint_area,
    );
}
