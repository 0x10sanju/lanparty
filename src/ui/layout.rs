use ratatui::layout::{Constraint, Flex, Layout, Rect};

/// Minimum terminal size needed for the adaptive layouts to stay readable.
pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 36;

/// Scales a design measurement to the available terminal extent while keeping
/// it inside both the requested bounds and the space actually available.
pub fn extent(available: u16, percent: u32, min: u16, max: u16) -> u16 {
    let scaled = (available as u32 * percent / 100) as u16;
    scaled.clamp(min.min(available), max.min(available))
}

/// Inset used around bordered panels, scaled to the available space.
pub fn inset(available: u16, percent: u32, max: u16) -> u16 {
    extent(available, percent, 0, max)
}

/// Sizes shared by the menu screens, derived from the area they are drawn in.
/// The percentages mirror the original proportions on a 140x40 terminal.
#[derive(Debug, Clone, Copy)]
pub struct MenuLayout {
    pub button_width: u16,
    pub box_width: u16,
    pub button_height: u16,
    pub row_height: u16,
    pub box_height: u16,
    pub spacing: u16,
}

impl MenuLayout {
    pub fn new(area: Rect) -> Self {
        let button_height = 3;

        Self {
            button_width: extent(area.width, 14, 12, 28),
            box_width: extent(area.width, 22, 18, 42),
            button_height,
            row_height: button_height + 1, // button + description line
            box_height: button_height + 2,
            spacing: 1,
        }
    }
    /// Vertical bands shared by the submenu screens.
    pub fn bands(self, area: Rect, with_warning: bool) -> MenuBands {
        if with_warning {
            let [_, title, _, options, warning, _] = Layout::vertical([
                Constraint::Percentage(10),
                Constraint::Percentage(20),
                Constraint::Percentage(3),
                Constraint::Percentage(50),
                Constraint::Percentage(5),
                Constraint::Percentage(10),
            ])
            .areas(area);
            MenuBands {
                title,
                options,
                warning: Some(warning),
            }
        } else {
            let [_, title, _, options, _] = Layout::vertical([
                Constraint::Percentage(10),
                Constraint::Percentage(20),
                Constraint::Percentage(5),
                Constraint::Percentage(50),
                Constraint::Percentage(10),
            ])
            .areas(area);
            MenuBands {
                title,
                options,
                warning: None,
            }
        }
    }

    /// Centers a box of `width` inside `area`.
    pub fn centered_width(self, area: Rect, width: u16) -> Rect {
        let [centered] = Layout::horizontal([Constraint::Length(width.min(area.width))])
            .flex(Flex::Center)
            .areas(area);
        centered
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MenuBands {
    pub title: Rect,
    pub options: Rect,
    pub warning: Option<Rect>,
}
