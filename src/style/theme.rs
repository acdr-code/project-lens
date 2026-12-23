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

pub fn github_theme() -> Theme {
    Theme::custom(
        "GitHub".to_string(),
        Palette {
            background: Color::from_rgb(0.051, 0.067, 0.090),
            text: Color::from_rgb(0.90, 0.93, 0.95),
            primary: Color::from_rgb(0.18, 0.51, 0.97),
            success: Color::from_rgb(0.25, 0.73, 0.33),
            danger: Color::from_rgb(0.97, 0.32, 0.29),
            warning: Color::from_rgb(0.82, 0.60, 0.20),
        },
    )
}

pub fn hacker_theme() -> Theme {
    Theme::custom(
        "Hacker".to_string(),
        Palette {
            background: Color::from_rgb(0.015, 0.025, 0.020),
            text: Color::from_rgb(0.72, 0.96, 0.77),
            primary: Color::from_rgb(0.20, 1.0, 0.42),
            success: Color::from_rgb(0.30, 0.90, 0.45),
            danger: Color::from_rgb(1.0, 0.30, 0.35),
            warning: Color::from_rgb(0.85, 0.95, 0.35),
        },
    )
}

pub fn midnight_theme() -> Theme {
    Theme::custom(
        "Midnight".to_string(),
        Palette {
            background: Color::from_rgb(0.035, 0.055, 0.095),
            text: Color::from_rgb(0.85, 0.89, 0.96),
            primary: Color::from_rgb(0.43, 0.60, 0.95),
            success: Color::from_rgb(0.40, 0.78, 0.67),
            danger: Color::from_rgb(0.91, 0.40, 0.52),
            warning: Color::from_rgb(0.88, 0.69, 0.42),
        },
    )
}

pub fn cyberpunk_theme() -> Theme {
    Theme::custom(
        "Cyberpunk".to_string(),
        Palette {
            background: Color::from_rgb(0.063, 0.043, 0.122),
            text: Color::from_rgb(0.957, 0.937, 1.0),
            primary: Color::from_rgb(1.0, 0.180, 0.592),
            success: Color::from_rgb(0.0, 0.961, 0.831),
            danger: Color::from_rgb(1.0, 0.220, 0.392),
            warning: Color::from_rgb(0.988, 0.933, 0.039),
        },
    )
}
