use crate::data_handel::entry::ProjectEntry;
use crate::message::Message;
use crate::style;
use iced::Element;
use iced::widget::{button, column, container, text};

pub fn main_page(projects: &[ProjectEntry]) -> Element<'_, Message> {
    let mut project_list: iced::widget::Column<'_, Message> = iced::widget::Column::new();

    for (index, project) in projects.iter().enumerate() {
        let project_card = container(
            column![
                text!("Project Name: {}", project.name),
                text!("Project Path: {:?}", project.path),
                text!("Project repo URL: {}", project.repo_url),
                button("See Info")
                    .on_press(Message::OpenProject(index))
                    .style(style::buttons::default_button_style),
            ]
            .spacing(8),
        )
        .padding(15)
        .width(iced::Length::Fill)
        .style(style::cards::project_card_style);

        project_list = project_list.push(project_card);
    }

    column![
        text("Project-lens")
            .size(32)
            .width(iced::Length::Fill)
            .align_x(iced::alignment::Horizontal::Center),
        text("Lens for your projects | Get all of your project data and info in one place")
            .size(12)
            .width(iced::Length::Fill)
            .align_x(iced::alignment::Horizontal::Center),
        project_list.spacing(12),
        button("Add Project")
            .on_press(Message::OpenSetup)
            .style(style::buttons::add_project_button_style)
            .padding(15),
    ]
    .spacing(16)
    .padding(32)
    .into()
}
