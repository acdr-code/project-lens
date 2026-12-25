use iced::widget::button;
use iced::{Background, Border, Color};

pub fn default_button_style(theme: &iced::Theme, _status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(
            theme.extended_palette().primary.base.color,
        )),
        text_color: Color::BLACK,
        border: Border {
            radius: 18.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..Default::default()
    }
}

pub fn back_button_style(_theme: &iced::Theme, _status: button::Status) -> button::Style {
    button::Style {
        background: None,
        text_color: Color::from_rgb8(180, 195, 215),
        border: Border {
            radius: 10.0.into(),
            width: 1.0,
            color: Color::from_rgb8(101, 117, 140),
        },
        ..Default::default()
    }
}

pub fn add_project_button_style(theme: &iced::Theme, _status: button::Status) -> button::Style {
    let palette = theme.extended_palette();

    button::Style {
        background: Some(Background::Color(palette.success.base.color)),
        text_color: palette.success.base.text,
        border: Border {
            radius: 18.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..Default::default()
    }
}
