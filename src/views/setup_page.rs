use crate::message::Message;
use crate::style;
use iced::{
    Background, Border, Color, Element, Length, Theme,
    widget::{Space, button, column, container, row, rule, text, text_input},
};
use std::path::Path;

fn path_display(path: Option<&Path>, placeholder: &str) -> Element<'static, Message> {
    let content = path
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| placeholder.to_string());

    container(
        text(format!("› {content}"))
            .font(iced::Font::MONOSPACE)
            .size(13),
    )
    .width(Length::Fill)
    .padding([12, 14])
    .style(|theme: &Theme| {
        let mut border_color = theme.palette().text;
        border_color.a = 0.16;

        container::Style {
            background: Some(Background::Color(Color::from_rgba(0.5, 0.5, 0.5, 0.07))),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Some(theme.palette().text),
            ..Default::default()
        }
    })
    .into()
}

fn done_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Color::from_rgb(0.25, 0.62, 0.43),
        button::Status::Pressed => Color::from_rgb(0.17, 0.43, 0.30),
        _ => Color::from_rgb(0.21, 0.54, 0.37),
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color: Color::WHITE,
        border: Border {
            radius: 7.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn setup_page<'a>(
    path: Option<&'a Path>,
    test_path: Option<&'a Path>,
    repo_url: &'a str,
) -> Element<'a, Message> {
    let project_section = column![
        text("PROJECT DIRECTORY").size(12),
        row![
            path_display(path, "No folder selected"),
            button("Browse")
                .on_press(Message::BrowseFolder)
                .style(style::buttons::default_button_style),
        ]
        .spacing(12)
        .align_y(iced::Alignment::Center),
    ]
    .spacing(12);

    let test_section = column![
        text("TEST FILE").size(12),
        row![
            path_display(test_path, "No test file selected"),
            button("Browse")
                .on_press(Message::BrowseTestFile)
                .style(style::buttons::default_button_style),
        ]
        .spacing(12)
        .align_y(iced::Alignment::Center),
    ]
    .spacing(12);

    let github_section = column![
        text("GITHUB REPOSITORY").size(12),
        text_input("https://github.com/owner/repository", repo_url)
            .on_input(Message::RepoUrlChange)
            .on_paste(Message::RepoUrlChange),
    ]
    .spacing(12);

    let setup_card = container(
        column![
            project_section,
            rule::horizontal(1),
            test_section,
            rule::horizontal(1),
            github_section,
            rule::horizontal(1),
            row![
                Space::new().width(Length::Fill),
                button("Done")
                    .on_press(Message::CloseSetupViaDoneButton)
                    .padding([10, 28])
                    .style(done_button_style),
            ],
        ]
        .spacing(20),
    )
    .padding(24)
    .width(Length::Fill)
    .style(style::cards::project_card_style);

    column![
        text("Add New Project")
            .size(32)
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center),
        setup_card,
    ]
    .spacing(24)
    .padding(32)
    .width(Length::Fill)
    .into()
}
