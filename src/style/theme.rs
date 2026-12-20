use iced::Theme;
use iced::theme::Palette;

pub fn app_theme() -> Theme {
    Theme::custom(
        "Project-lens".to_string(),
        Palette {
            background: iced::Color::from_rgb8(32, 45, 67),
            text: iced::Color::from_rgb8(230, 237, 247),
            primary: iced::Color::from_rgb8(138, 180, 248),
            success: iced::Color::from_rgb8(129, 199, 132),
            danger: iced::Color::from_rgb8(239, 120, 120),
            warning: iced::Color::from_rgb8(239, 120, 120),
        },
    )
}
