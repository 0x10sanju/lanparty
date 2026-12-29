use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};

use crate::{
    state::ui::UiState,
    ui::{
        layout::{MenuLayout, extent},
        widgets::{border_style, description_style, draw_banner, draw_option},
    },
};

pub const GROUP_CHAT_MODES_MAX_INDEX: usize = 2;

pub fn draw_group_chat_modes_menu(frame: &mut Frame, area: Rect, ui_state: &UiState) {
    let metrics = MenuLayout::new(area);
    let bands = metrics.bands(area, true);

    draw_banner(
        frame,
        bands.title,
        include_str!("../../../assets/banners/group_chat.txt"),
        ui_state,
    );

    let [client_area, host_area, back_area] =
        Layout::vertical([Constraint::Length(metrics.row_height); 3])
            .spacing(metrics.spacing)
            .flex(Flex::Center)
            .areas(bands.options);

    draw_option(
        frame,
        client_area,
        "Client",
        "Join an existing group chat",
        ui_state.submenu_hovered == Some(0),
        metrics,
        ui_state,
    );

    draw_option(
        frame,
        host_area,
        "Host",
        "Create a new group chat for others to join",
        ui_state.submenu_hovered == Some(1),
        metrics,
        ui_state,
    );

    draw_option(
        frame,
        back_area,
        "Back",
        "Return to the previous menu",
        ui_state.submenu_hovered == Some(2),
        metrics,
        ui_state,
    );

    let warning_text = ui_state
        .group_chat_notice
        .as_deref()
        .unwrap_or("You cant go back after selecting a chat mode");
    if let Some(warning) = bands.warning {
        frame.render_widget(
            Paragraph::new(warning_text)
                .style(description_style(ui_state))
                .alignment(Alignment::Center),
            warning,
        );
    }

    if let Some(notice) = &ui_state.group_chat_notice {
        draw_notice_popup(frame, area, ui_state, notice);
    }
}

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

fn fade_background(area: Rect, buf: &mut ratatui::buffer::Buffer, popup: Rect, theme_bg: Color) {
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
    fn render(self, area: Rect, buf: &mut ratatui::buffer::Buffer) {
        fade_background(area, buf, self.popup, self.theme_bg);
    }
}

fn draw_notice_popup(frame: &mut Frame, area: Rect, ui_state: &UiState, notice: &str) {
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
            Line::from(" Notice ").style(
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

    let [_, msg_area, gap, hint_area, _] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(inner);

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            notice,
            Style::default()
                .fg(colors.text)
                .add_modifier(Modifier::BOLD),
        )))
        .alignment(Alignment::Center),
        msg_area,
    );
    frame.render_widget(Paragraph::new(""), gap);
    frame.render_widget(
        Paragraph::new("Enter or Esc to close")
            .style(Style::default().fg(colors.accent))
            .alignment(Alignment::Center),
        hint_area,
    );
}
