use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
};

use crate::{
    state::ui::UiState,
    ui::{
        layout::MenuLayout,
        widgets::{draw_banner, draw_option},
    },
};

pub const FILE_TRANSFER_OPTIONS_MAX_INDEX: usize = 2;

pub fn draw_file_transfer_menu(frame: &mut Frame, area: Rect, ui_state: &UiState) {
    let metrics = MenuLayout::new(area);
    let bands = metrics.bands(area, false);

    draw_banner(
        frame,
        bands.title,
        include_str!("../../../assets/banners/file_transfer.txt"),
        ui_state,
    );

    let [send_area, receive_area, back_area] =
        Layout::vertical([Constraint::Length(metrics.row_height); 3])
            .spacing(metrics.spacing)
            .flex(Flex::Center)
            .areas(bands.options);

    draw_option(
        frame,
        send_area,
        "Send a file",
        "Send a file to another device",
        ui_state.submenu_hovered == Some(0),
        metrics,
        ui_state,
    );

    draw_option(
        frame,
        receive_area,
        "Receive file",
        "Receive a file from another device",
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
}
