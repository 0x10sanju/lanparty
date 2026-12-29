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

pub const THEME_OPTIONS_MAX_INDEX: usize = 3;

pub fn draw_themes_menu(frame: &mut Frame, inner: Rect, ui_state: &UiState) {
    let metrics = MenuLayout::new(inner);
    let bands = metrics.bands(inner, false);

    draw_banner(
        frame,
        bands.title,
        include_str!("../../../assets/banners/themes.txt"),
        ui_state,
    );

    let [dark_area, light_area, trueblack_area, back_area] =
        Layout::vertical([Constraint::Length(metrics.row_height); 4])
            .spacing(metrics.spacing)
            .flex(Flex::Center)
            .areas(bands.options);

    draw_option(
        frame,
        dark_area,
        "Dark",
        "Default theme",
        ui_state.submenu_hovered == Some(0),
        metrics,
        ui_state,
    );

    draw_option(
        frame,
        light_area,
        "Light",
        "Kintsugi White",
        ui_state.submenu_hovered == Some(1),
        metrics,
        ui_state,
    );

    draw_option(
        frame,
        trueblack_area,
        "True Black",
        "Pure black theme",
        ui_state.submenu_hovered == Some(2),
        metrics,
        ui_state,
    );

    draw_option(
        frame,
        back_area,
        "Back",
        "Return to the previous menu",
        ui_state.submenu_hovered == Some(3),
        metrics,
        ui_state,
    );
}
