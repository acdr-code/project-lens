use iced::{
    Element, Length,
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

    let output = match result {
        Some(output) if !output.is_empty() => output,
        Some(_) => "(No output)",
        None => "Test output will appear here...",
    };

    let header = row![
        button("← Back").on_press(Message::BackToMainPage),
        column![text("Test Runner").size(28), text(project_name).size(14),].spacing(6),
        run_button,
    ]
    .spacing(16)
    .align_y(iced::Alignment::Center);

    let output_box = container(scrollable(text(output.to_string()).size(14)))
        .width(Length::Fill)
        .height(Length::Fixed(450.0))
        .padding(16);

    column![header, output_box,]
        .spacing(20)
        .padding(24)
        .width(Length::Fill)
        .into()
}
