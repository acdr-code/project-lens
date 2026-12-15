use iced::widget::{button, column, text};
use iced::Element;
use crate::message::Message;

pub fn main_page() -> Element<'static ,Message> {
    column![
        text("Project-lens").size(32).width(iced::Length::Fill).align_x(iced::alignment::Horizontal::Center),
        text("Lens for your big projects | Get all of your project data and info in one place").size(12).width(iced::Length::Fill).align_x(iced::alignment::Horizontal::Center),
        button("Add Project").on_press(Message::OpenSetup),
    ]
    .spacing(16)
    .padding(32)
    .into()
}