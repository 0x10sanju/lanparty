use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Wrap},
};

use std::{collections::HashSet, net::Ipv4Addr};

use crate::{
    network::protocol::User,
    state::{group_chat::ChatMessage, ui::UiState},
    ui::{
        layout::{extent, inset},
        widgets::{border_style, text_style},
    },
};

/// Shared renderer for the host and client group chat views.
pub fn draw_chat_view(
    frame: &mut Frame,
    inner: Rect,
    ui_state: &mut UiState,
    messages: &[ChatMessage],
    users: &[User],
    muted_ips: Option<&HashSet<Ipv4Addr>>,
) {
    let colors = ui_state.theme.colors();

    let area = inner.inner(Margin {
        horizontal: inset(inner.width, 1, 1),
        vertical: 0,
    });

    let input_height = extent(area.height, 13, 4, 7);
    let info_width = extent(area.width, 28, 22, 44);

    let [chat_area, input_area] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(input_height)]).areas(area);

    let [messages_area, info_area] =
        Layout::horizontal([Constraint::Min(1), Constraint::Length(info_width)]).areas(chat_area);

    // Messages
    let messages_block = Block::bordered()
        .title(
            Line::from(" Messages ").style(
                Style::default()
                    .fg(colors.text)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Thick)
        .border_style(border_style(ui_state));

    let messages_inner = messages_block.inner(messages_area);
    frame.render_widget(messages_block, messages_area);

    let mut message_lines = Vec::new();

    for message in messages {
        let username = users
            .iter()
            .find(|user| user.ip == message.sender)
            .map_or("Unknown", |user| user.username.as_str());

        message_lines.push(Line::from(vec![
            Span::styled(
                username,
                Style::default()
                    .fg(colors.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(": ", Style::default().fg(colors.text)),
            Span::styled(&message.message, Style::default().fg(colors.text)),
        ]));

        message_lines.push(Line::default());
    }

    let messages_rect = messages_inner.inner(Margin {
        horizontal: inset(messages_inner.width, 3, 3),
        vertical: inset(messages_inner.height, 5, 1),
    });

    let rect_width = messages_rect.width.max(1) as usize;

    let wrapped_lines: u16 = message_lines
        .iter()
        .map(|line| line.width().max(1).div_ceil(rect_width) as u16)
        .sum();

    let max_scroll = wrapped_lines.saturating_sub(messages_rect.height);
    ui_state.chat_max_scroll = max_scroll;

    let scroll = if ui_state.chat_at_bottom {
        max_scroll
    } else {
        ui_state.chat_scroll.min(max_scroll)
    };

    frame.render_widget(
        Paragraph::new(message_lines)
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0)),
        messages_rect,
    );

    // Users
    let users_block = Block::bordered()
        .title(
            Line::from(" Users ").style(
                Style::default()
                    .fg(colors.text)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .border_type(BorderType::Thick)
        .border_style(border_style(ui_state));

    let users_inner = users_block.inner(info_area);
    frame.render_widget(users_block, info_area);

    let mut user_lines = Vec::new();

    for user in users {
        let status_color = if user.online {
            ratatui::style::Color::LightGreen
        } else {
            ratatui::style::Color::LightRed
        };

        let mut name_spans = vec![
            Span::styled("● ", Style::default().fg(status_color)),
            Span::styled(&user.username, text_style(ui_state)),
        ];
        if muted_ips.is_some_and(|set| set.contains(&user.ip)) {
            name_spans.push(Span::styled(" [muted]", Style::default().fg(colors.accent)));
        }
        user_lines.push(Line::from(name_spans));

        user_lines.push(Line::styled(
            format!("  {}", user.ip),
            Style::default().fg(colors.text),
        ));

        user_lines.push(Line::default());
    }

    frame.render_widget(
        Paragraph::new(user_lines).alignment(Alignment::Left),
        users_inner.inner(Margin {
            horizontal: 2,
            vertical: inset(users_inner.height, 5, 1),
        }),
    );

    // Command suggestions popup
    if ui_state.ac_open {
        let is_host = ui_state.gc_mode == Some(crate::state::ui::GroupChatMode::Host);
        let all: Vec<(&str, &str)> = if is_host {
            vec![
                ("/kick", "Kick a client by IP"),
                ("/mute", "Mute a client by IP"),
                ("/leave", "Leave the current group"),
                ("/quit", "Exit the application"),
                ("/exit", "Exit the application"),
            ]
        } else {
            vec![
                ("/leave", "Leave the current group"),
                ("/quit", "Exit the application"),
                ("/exit", "Exit the application"),
            ]
        };
        let q = ui_state.input.to_lowercase();
        let sugg: Vec<(&str, &str)> = all.into_iter().filter(|(n, _)| n.starts_with(&q)).collect();
        if !sugg.is_empty() {
            let max_h = input_area.y.saturating_sub(messages_area.y + 2);
            let h = (sugg.len() as u16 + 2).min(max_h).max(3);
            let popup_width = 44u16.min(input_area.width.saturating_sub(4));
            let popup_y = input_area.y.saturating_sub(h + 1);
            let popup_area = Rect {
                x: messages_area.x + 2,
                y: popup_y,
                width: popup_width,
                height: h,
            };
            frame.render_widget(ratatui::widgets::Clear, popup_area);
            let block = Block::bordered()
                .title(
                    Line::from(" Commands ").style(
                        Style::default()
                            .fg(colors.text)
                            .add_modifier(Modifier::BOLD),
                    ),
                )
                .border_type(BorderType::Thick)
                .border_style(border_style(ui_state))
                .style(Style::default().bg(colors.background).fg(colors.text));
            let inner_popup = block.inner(popup_area);
            frame.render_widget(block, popup_area);
            let lines: Vec<Line> = sugg
                .iter()
                .enumerate()
                .map(|(i, (name, desc))| {
                    let selected = i == ui_state.ac_index;
                    let style = if selected {
                        Style::default()
                            .fg(colors.selected)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(colors.text)
                    };
                    Line::from(vec![
                        Span::styled(if selected { "> " } else { "  " }, style),
                        Span::styled(format!("{:<7}", name), style),
                        Span::styled(format!(" {}", desc), Style::default().fg(colors.accent)),
                    ])
                })
                .collect();
            frame.render_widget(
                Paragraph::new(lines).style(Style::default().bg(colors.background)),
                inner_popup,
            );
        }
    }

    // Input
    let title = if let Some(notice) = &ui_state.chat_notice {
        format!(" Input - {} | {} ", ui_state.username, notice)
    } else {
        format!(" Input - {} ", ui_state.username)
    };
    let input_block = Block::bordered()
        .title(
            Line::from(title).style(
                Style::default()
                    .fg(colors.text)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .border_type(BorderType::Double)
        .border_style(border_style(ui_state));

    let input_inner = input_block.inner(input_area);
    frame.render_widget(input_block, input_area);

    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();

    let cursor_visible = (millis / 500).is_multiple_of(2);

    let input = if cursor_visible {
        format!("{}█", ui_state.input)
    } else {
        format!("{} ", ui_state.input)
    };

    let input_rect = input_inner.inner(Margin {
        horizontal: inset(input_inner.width, 1, 1),
        vertical: 0,
    });
    let [_, input_line, _] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(input_rect);

    let input_width = input_rect.width.max(1) as usize;

    let visible_input: String = if input.chars().count() > input_width {
        let skip = input.chars().count() - input_width;
        input.chars().skip(skip).collect()
    } else {
        input
    };

    frame.render_widget(
        Paragraph::new(visible_input)
            .style(Style::default().fg(colors.text))
            .wrap(Wrap { trim: false }),
        input_line,
    );
}
