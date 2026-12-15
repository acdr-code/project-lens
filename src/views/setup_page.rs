use iced::widget::{column, text, button, text_input};
use iced::Element;
use crate::message::Message;

pub fn setup_page() -> Element<'static ,Message> {
    column![
        text("Add your project").size(32).width(iced::Length::Fill).align_x(iced::alignment::Horizontal::Center),
        button("Browse"),
        text("Repository Link:").size(16),
        text_input("Your Repository link here", ""),
        button("Done"),
    ].into()
}