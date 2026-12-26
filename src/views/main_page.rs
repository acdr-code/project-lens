use crate::data_handel::entry::ProjectEntry;
use crate::message::Message;
use crate::style;
use iced::Element;
use iced::widget::{Space, button, column, container, row, text};
use iced::{Length, alignment};

pub fn main_page(projects: &[ProjectEntry]) -> Element<'_, Message> {
    let mut project_list: iced::widget::Column<'_, Message> = iced::widget::Column::new();

    for (index, project) in projects.iter().enumerate() {
        let project_card = container(
            column![
                text!("Project Name: {}", project.name),
                text!("Project Path: {}", project.path.display()),
                text!("Project repo URL: {}", project.repo_url),
                row![
                    button("See Info")
                        .on_press(Message::OpenProject(index))
                        .style(style::buttons::default_button_style),
                    button("Commit Graph")
                        .on_press(Message::OpenGraph(index))
                        .style(style::buttons::default_button_style),
                    button("Test")
                        .on_press(Message::OpenTest(index))
                        .style(style::buttons::default_button_style),
                ]
                .spacing(10),
            ]
            .spacing(8),
        )
        .padding(15)
        .width(Length::Fill)
        .style(style::cards::project_card_style);

        project_list = project_list.push(project_card);
    }

    let header = iced::widget::stack![
        container(
            text("Project-lens")
                .size(30)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center)
        )
        .width(Length::Fill),
        row![
            button("⚙️")
                .on_press(Message::OpenSettings)
                .padding([6, 12])
                .style(style::buttons::back_button_style),
            Space::new().width(Length::Fill),
        ]
        .align_y(alignment::Vertical::Center),
    ]
    .width(Length::Fill);

    column![
        header,
        text("Lens for your projects | Get all of your project data and info in one place")
            .size(12)
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Center),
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
