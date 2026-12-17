use iced::widget::{button, column, text};
use iced::Element;
use crate::data_handel::entry::ProjectEntry;
use crate::message::Message;

pub fn main_page(projects: &[ProjectEntry]) -> Element<'_ ,Message> {
    let mut project_list: iced::widget::Column<'_, Message> = iced::widget::Column::new();
    
    for (index, project) in projects.iter().enumerate() {
        let project_card = column![
            text!("-----------------------------------------------"),
            text!("Project Name: {}", project.name),
            text!("Project Path: {:?}", project.path),
            text!("Project repo URL: {}", project.repo_url),
            button("See Info").on_press(Message::OpenProject(index)),
            text!("-----------------------------------------------"),
        ];

        project_list = project_list.push(project_card);
    };


    column![
        text("Project-lens").size(32).width(iced::Length::Fill).align_x(iced::alignment::Horizontal::Center),
        text("Lens for your big projects | Get all of your project data and info in one place").size(12).width(iced::Length::Fill).align_x(iced::alignment::Horizontal::Center),
        project_list,
        button("Add Project").on_press(Message::OpenSetup),
    ]
    .spacing(16)
    .padding(32)
    .into()
}