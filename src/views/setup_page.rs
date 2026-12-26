use crate::message::Message;
use crate::style;
use iced::Element;
use iced::widget::{button, column, container, text, text_input};
use std::path::Path;

pub fn setup_page<'a>(
    path: Option<&'a Path>,
    test_path: Option<&'a Path>,
    repo_url: &'a str,
) -> Element<'a, Message> {
    let path_content = if let Some(path) = path {
        text(path.display().to_string())
    } else {
        text("No folder selected")
    };

    let test_path_content = if let Some(path) = test_path {
        text(path.display().to_string())
    } else {
        text("No test file selected")
    };

    let setup_card = container(
        column![
            text("Project Directory").size(18),
            button("Browse")
                .on_press(Message::BrowseFolder)
                .style(style::buttons::default_button_style),
            path_content,
            text("Test File").size(18),
            button("Browse Test File")
                .on_press(Message::BrowseTestFile)
                .style(style::buttons::default_button_style),
            test_path_content,
            text("GitHub Repository URL").size(18),
            text_input("https://github.com/owner/repository", repo_url)
                .on_input(Message::RepoUrlChange)
                .on_paste(Message::RepoUrlChange),
            button("Add Project")
                .on_press(Message::CloseSetupViaDoneButton)
                .style(style::buttons::default_button_style),
        ]
        .spacing(16),
    )
    .padding(24)
    .width(iced::Length::Fill)
    .style(style::cards::project_card_style);

    column![
        text("Add New Project")
            .size(32)
            .width(iced::Length::Fill)
            .align_x(iced::alignment::Horizontal::Center),
        setup_card,
    ]
    .spacing(24)
    .padding(32)
    .width(iced::Length::Fill)
    .into()
}
