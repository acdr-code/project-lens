use iced::Color;
use iced::Theme;
use iced::theme::Palette;

pub fn light_theme() -> Theme {
    Theme::custom(
        "Project-lens Light".to_string(),
        Palette {
            background: Color::from_rgb(0.94, 0.93, 0.90),
            text: Color::from_rgb(0.20, 0.22, 0.25),
            primary: Color::from_rgb(0.75, 0.39, 0.23),
            success: Color::from_rgb(0.22, 0.48, 0.34),
            danger: Color::from_rgb(0.72, 0.28, 0.25),
            warning: Color::from_rgb(0.72, 0.47, 0.22),
        },
    )
}

pub fn dark_theme() -> Theme {
    Theme::custom(
        "Project-lens Dark".to_string(),
        Palette {
            background: Color::from_rgb(0.055, 0.075, 0.11),
            text: Color::from_rgb(0.90, 0.92, 0.95),
            primary: Color::from_rgb(0.95, 0.48, 0.23),
            success: Color::from_rgb(0.43, 0.76, 0.53),
            danger: Color::from_rgb(0.92, 0.38, 0.38),
            warning: Color::from_rgb(0.95, 0.65, 0.28),
        },
    )
}
