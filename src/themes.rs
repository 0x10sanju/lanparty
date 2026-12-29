use ratatui::style::Color;

pub struct ThemeStyle {
    pub background: Color,
    pub accent: Color,

    pub text: Color,
    pub banner: Color,

    pub selected: Color,
}

pub enum Theme {
    // Dark mode
    // background: rgb(26, 26, 26)
    // accent: rgb(223, 208, 184)
    // text: rgb(250, 240, 230)
    // banner: rgb(236, 223, 204)
    // selected: rgb(220, 190, 120)
    Dark,

    // Light mode
    // background: rgb(250, 248, 245)
    // accent: rgb(212, 175, 55)
    // text: rgb(34, 32, 30)
    // banner: rgb(236, 207, 122)
    // selected: rgb(184, 134, 11)
    Light,

    // True Black Dark mode
    TrueBlack,
}

impl Theme {
    pub fn colors(&self) -> ThemeStyle {
        match self {
            Theme::Dark => ThemeStyle {
                background: Color::Rgb(26, 26, 26),  // rgb(26, 26, 26)
                accent: Color::Rgb(223, 208, 184),   // rgb(223, 208, 184)
                text: Color::Rgb(250, 240, 230),     // rgb(250, 240, 230)
                banner: Color::Rgb(236, 223, 204),   // rgb(236, 223, 204)
                selected: Color::Rgb(220, 190, 120), // rgb(220, 190, 120)
            },
            Theme::Light => ThemeStyle {
                background: Color::Rgb(250, 248, 245), // rgb(250, 248, 245)
                accent: Color::Rgb(212, 175, 55),      // rgb(212, 175, 55)
                text: Color::Rgb(34, 32, 30),          // rgb(34, 32, 30)
                banner: Color::Rgb(236, 207, 122),     // rgb(236, 207, 122)
                selected: Color::Rgb(184, 134, 11),    // rgb(184, 134, 11)
            },
            Theme::TrueBlack => ThemeStyle {
                background: Color::Rgb(0, 0, 0),
                accent: Color::Rgb(180, 180, 180),
                text: Color::Rgb(230, 230, 230),
                banner: Color::Rgb(200, 200, 200),
                selected: Color::Rgb(255, 255, 255),
            },
        }
    }
}
