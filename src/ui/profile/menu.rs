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

pub const PROFILE_OPTIONS_MAX_INDEX: usize = 1;

pub fn draw_profile_menu(frame: &mut Frame, area: Rect, ui_state: &UiState) {
    let metrics = MenuLayout::new(area);
    let bands = metrics.bands(area, false);

    draw_banner(
        frame,
        bands.title,
        include_str!("../../../assets/banners/profile.txt"),
        ui_state,
    );

    let [info_area, change_area, back_area] = Layout::vertical([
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

    let info = if ui_state.input_mode == Some(InputMode::ChangeUsername) {
        ui_state.username.clone()
    } else {
        format!(
            "Username: {}\n\nLocal IP: {}",
            ui_state.username, ui_state.local_ip
        )
    };

    draw_box(
        frame,
        info_area,
        metrics.box_height,
        metrics.box_width,
        &info,
        ui_state,
    );

    draw_option(
        frame,
        change_area,
        "Change username",
        if ui_state.input_mode == Some(InputMode::ChangeUsername) {
            "Enter to confirm and Esc to cancel"
        } else {
            "Requires atleast 3 characters"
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
