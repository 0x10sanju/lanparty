use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
};

use crate::{
    state::ui::{InputMode, UiState},
    ui::{
        layout::MenuLayout,
        widgets::{draw_banner, draw_box, draw_option},
    },
};

pub const DIRECT_CHAT_MODES_MAX_INDEX: usize = 1;

pub fn draw_direct_chat_modes_menu(frame: &mut Frame, area: Rect, ui_state: &UiState) {
    let metrics = MenuLayout::new(area);
    let bands = metrics.bands(area, true);

    draw_banner(
        frame,
        bands.title,
        include_str!("../../../assets/banners/direct_chat.txt"),
        ui_state,
    );

    let [info_area, connect_area, back_area] = Layout::vertical([
        Constraint::Length(metrics.box_height),
        Constraint::Length(metrics.row_height),
        Constraint::Length(metrics.row_height),
    ])
    .spacing(metrics.spacing)
    .flex(Flex::Center)
    .areas(bands.options);

    let shift = (metrics.box_height / 10).max(1);
    let info_area = Rect {
        y: info_area.y.saturating_sub(shift),
        ..info_area
    };

    let ip_display = if ui_state.input_mode == Some(InputMode::DirectChat) {
        ui_state.input.clone()
    } else {
        format!("Your IP: {}", ui_state.local_ip)
    };

    draw_box(
        frame,
        info_area,
        metrics.box_height,
        metrics.box_width,
        &ip_display,
        ui_state,
    );

    draw_option(
        frame,
        connect_area,
        "Connect",
        if ui_state.input_mode == Some(InputMode::DirectChat) {
            "Enter to connect and Esc to cancel"
        } else {
            "Enter an IP address to connect"
        },
        ui_state.submenu_hovered == Some(0),
        metrics,
        ui_state,
    );

    draw_option(
        frame,
        back_area,
        "Back",
        "Return to the previous menu",
        ui_state.submenu_hovered == Some(1),
        metrics,
        ui_state,
    );
}
