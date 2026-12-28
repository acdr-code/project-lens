use crate::message::Message;
use crate::style;

use iced::{
    Element, Length,
    widget::{Space, button, column, container, row, rule, text},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarSection {
    GeneralInfo,
    CommitGraph,
    TestRunner,
}

pub fn project_sidebar<'a>(
    project_name: &'a str,
    selected_index: Option<usize>,
    active: SidebarSection,
) -> Element<'a, Message> {
    let general = sidebar_button(
        "▣",
        "General Info",
        active == SidebarSection::GeneralInfo,
        selected_index.map(Message::OpenProject),
    );

    let graph = sidebar_button(
        "⌘",
        "Commit Graph",
        active == SidebarSection::CommitGraph,
        selected_index.map(Message::OpenGraph),
    );

    let test = sidebar_button(
        "›_",
        "Test Runner",
        active == SidebarSection::TestRunner,
        selected_index.map(Message::OpenTest),
    );

    container(
        column![
            text("PROJECT LENS").size(11),
            text(project_name).size(17),
            rule::horizontal(1),
            text("WORKSPACE").size(10),
            general,
            graph,
            test,
            Space::new().height(Length::Fill),
            rule::horizontal(1),
            button(
                row![text("←").size(16), text("All Projects").size(12),]
                    .spacing(9)
                    .align_y(iced::Alignment::Center)
            )
            .on_press(Message::BackToMainPage)
            .style(style::buttons::back_button_style)
            .width(Length::Fill)
            .padding(10),
        ]
        .spacing(12),
    )
    .padding(14)
    .width(Length::Fixed(190.0))
    .height(Length::Fill)
    .style(style::cards::project_card_style)
    .into()
}

fn sidebar_button<'a>(
    icon: &'a str,
    label: &'a str,
    active: bool,
    message: Option<Message>,
) -> Element<'a, Message> {
    let indicator = if active { "●" } else { "○" };

    let content = row![
        text(indicator).size(10),
        text(icon).size(15),
        text(label).size(13),
    ]
    .spacing(9)
    .align_y(iced::Alignment::Center);

    let mut item = button(content)
        .width(Length::Fill)
        .padding([11, 8])
        .style(style::buttons::default_button_style);

    if let Some(message) = message {
        item = item.on_press(message);
    }

    item.into()
}
