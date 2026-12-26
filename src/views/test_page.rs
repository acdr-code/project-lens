use iced::{
    Background, Border, Color, Element, Length, Theme,
    widget::{button, column, container, row, scrollable, text},
};

use crate::message::Message;

pub fn test_page<'a>(
    project_name: &'a str,
    result: Option<&'a str>,
    is_running: bool,
) -> Element<'a, Message> {
    let run_button = if is_running {
        button("Running...")
    } else {
        button("▶ Run Tests").on_press(Message::RunTest)
    };

    let output = result.unwrap_or("Test output will appear here...");

    let header = row![
        button("← Back").on_press(Message::BackToMainPage),
        column![text("Test Runner").size(28), text(project_name).size(14),].spacing(6),
        run_button,
    ]
    .spacing(16)
    .align_y(iced::Alignment::Center);

    let output_box = container(
        scrollable(
            text(output)
                .size(14)
                .font(iced::Font::MONOSPACE)
                .color(Color::from_rgb(0.85, 0.9, 0.85)),
        )
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(450.0))
    .padding(16)
    .style(|_theme: &Theme| container::Style {
        background: Some(Background::Color(Color::from_rgb(0.08, 0.09, 0.10))),
        border: Border {
            color: Color::from_rgb(0.2, 0.22, 0.24),
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    });

    column![header, text("Output").size(16), output_box,]
        .spacing(16)
        .padding(24)
        .width(Length::Fill)
        .into()
}
