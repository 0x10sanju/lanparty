use std::io::ErrorKind;

use color_eyre::eyre::Report;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Text},
    widgets::{Block, BorderType, Paragraph},
};

use crate::{
    network::protocol::PORT,
    state::ui::UiState,
    ui::layout::{extent, inset},
};

pub fn draw_error_page(frame: &mut Frame, inner: Rect, ui_state: &UiState, err: &Report) {
    let colors = ui_state.theme.colors();

    let area = inner.inner(Margin {
        horizontal: inset(inner.width, 1, 1),
        vertical: 0,
    });

    frame.render_widget(
        Block::bordered()
            .border_type(BorderType::Double)
            .border_style(Style::default().fg(colors.accent)),
        area,
    );

    let io_kind = err
        .downcast_ref::<std::io::Error>()
        .map(std::io::Error::kind)
        .or_else(|| {
            err.root_cause()
                .downcast_ref::<std::io::Error>()
                .map(std::io::Error::kind)
        });

    let error = match io_kind {
        Some(ErrorKind::AddrInUse) => format!(
            "Port {PORT} is already in use. Run \"lsof -i :{PORT}\" to find what's using the port"
        ),
        Some(ErrorKind::PermissionDenied) => "Permission denied".to_string(),
        Some(ErrorKind::AddrNotAvailable) => "No valid network interface found".to_string(),
        Some(ErrorKind::ConnectionRefused) => "Couldn't connect to the host".to_string(),
        Some(ErrorKind::ConnectionReset) => "Connection was lost".to_string(),
        Some(ErrorKind::ConnectionAborted) => "Connection was aborted".to_string(),
        Some(ErrorKind::NotConnected) => "Not connected to a server".to_string(),
        Some(ErrorKind::TimedOut) => "Connection timed out".to_string(),
        Some(ErrorKind::BrokenPipe) => "Connection was closed".to_string(),
        Some(ErrorKind::HostUnreachable) => "Host is unreachable".to_string(),
        Some(ErrorKind::NetworkUnreachable) => "Network is unreachable".to_string(),
        Some(ErrorKind::InvalidData) => "Received invalid data".to_string(),
        Some(ErrorKind::InvalidInput) => "Invalid input".to_string(),
        Some(ErrorKind::NotFound) => "Required resource not found".to_string(),
        Some(ErrorKind::Other) | None => err.to_string(),
        Some(_) => "Something went wrong".to_string(),
    };

    let text = Text::from(vec![
        Line::from("Unable to continue").style(
            Style::default()
                .fg(colors.text)
                .add_modifier(Modifier::BOLD),
        ),
        Line::from(""),
        Line::from(error).style(
            Style::default()
                .fg(colors.text)
                .add_modifier(Modifier::BOLD),
        ),
        Line::from(""),
        Line::from("Press any key to exit").style(
            Style::default()
                .fg(colors.text)
                .add_modifier(Modifier::BOLD),
        ),
    ]);

    let text_height = extent(area.height, 18, 5, 9);
    let [text_area] = Layout::vertical([Constraint::Length(text_height)])
        .flex(Flex::Center)
        .areas(area);

    frame.render_widget(
        Paragraph::new(text)
            .alignment(Alignment::Center)
            .wrap(ratatui::widgets::Wrap { trim: true }),
        text_area,
    );
}
