use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Clear, Paragraph},
};

use crate::{
    state::ui::UiState,
    ui::{
        layout::{MenuLayout, extent},
        widgets::{border_style, selected_border_style, text_style},
    },
};

pub const DIRECT_CHAT_SELECTOR_MAX_INDEX: usize = 2;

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

pub fn draw_direct_chat_selector(frame: &mut Frame, area: Rect, ui_state: &UiState) {
    let colors = ui_state.theme.colors();
    let metrics = MenuLayout::new(area);

    let popup_width = extent(area.width, 30, 30, 46);
    let row_h = metrics.row_height.max(metrics.button_height + 1);
    let popup_height = (row_h * 3 + 4).min(area.height.saturating_sub(2)).max(10);

    let [popup_v] = Layout::vertical([Constraint::Length(popup_height)])
        .flex(Flex::Center)
        .areas(area);
    let [popup] = Layout::horizontal([Constraint::Length(
        popup_width.min(area.width.saturating_sub(2)),
    )])
    .flex(Flex::Center)
    .areas(popup_v);

    let theme_bg = colors.background;
    let popup_area = popup;
    frame.render_widget(
        FadeBackdrop {
            popup: popup_area,
            theme_bg,
        },
        area,
    );
    frame.render_widget(Clear, popup);

    let block = Block::bordered()
        .title(
            Line::from(" Direct chat ").style(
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

    let rows = Layout::vertical([Constraint::Length(row_h); 3])
        .spacing(0)
        .flex(Flex::Center)
        .split(inner);

    let labels = ["LAN", "Online", "Back"];
    let descs = [
        "Connect over local network",
        "Coming soon",
        "Return to the previous menu",
    ];

    for (i, (label, desc)) in labels.iter().zip(descs.iter()).enumerate() {
        let row = rows[i];
        let [btn_row, desc_area] = Layout::vertical([
            Constraint::Length(metrics.button_height.min(row.height)),
            Constraint::Min(1),
        ])
        .areas(row);
        let [btn_area] = Layout::horizontal([Constraint::Length(
            metrics
                .button_width
                .min(btn_row.width.saturating_sub(4))
                .max(10),
        )])
        .flex(Flex::Center)
        .areas(btn_row);
        let hovered = ui_state.submenu_hovered == Some(i);

        let btn = Block::bordered()
            .border_type(BorderType::Double)
            .border_style(if hovered {
                selected_border_style(ui_state)
            } else {
                border_style(ui_state)
            })
            .style(Style::default().bg(colors.background));
        let btn_inner = btn.inner(btn_area);
        frame.render_widget(btn, btn_area);

        let style = text_style(ui_state);
        frame.render_widget(
            Paragraph::new(*label)
                .style(style)
                .alignment(Alignment::Center),
            btn_inner,
        );
        if hovered {
            frame.render_widget(
                Paragraph::new("»").style(style).alignment(Alignment::Left),
                btn_inner,
            );
            frame.render_widget(
                Paragraph::new("«").style(style).alignment(Alignment::Right),
                btn_inner,
            );
        }
        frame.render_widget(
            Paragraph::new(*desc)
                .style(Style::default().fg(colors.text).bg(colors.background))
                .alignment(Alignment::Center),
            desc_area,
        );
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
