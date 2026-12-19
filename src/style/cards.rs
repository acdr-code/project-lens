use iced::widget::container;
use iced::{Border, Color};

pub fn project_card_style(
    _theme: &iced::Theme,
) -> container::Style {
    container::Style {
        background: None,
        border: Border {
            color: Color::from_rgb8(101, 117, 140),
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}