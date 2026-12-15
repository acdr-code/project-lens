use iced::widget::{column, text, button, text_input};
use iced::Element;
use crate::message::Message;
use std::path::Path;

pub fn setup_page<'a>(path: Option<&'a Path>, repo_url: &'a str) -> Element<'a, Message> {
    column![
        text("Add your project").size(32).width(iced::Length::Fill).align_x(iced::alignment::Horizontal::Center),
        button("Browse").on_press(Message::BrowseFolder),
        if let Some(path) = path {
            text(path.display().to_string())
        } else {
            text("No folder selected")
        },
        text("Repository Link:").size(16),
        text_input("Your Repository link here", repo_url).on_input(Message::RepoUrlChange),
        button("Done").on_press(Message::CloseSetupViaDoneButton),
    ].into()
}