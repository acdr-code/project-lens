use iced::widget::{column, text, button};
use iced::Element;
use crate::data_handel::entry::ProjectEntry;
use crate::message::Message;

pub fn project_page(project_info: &ProjectEntry) -> Element<'_, Message> {
    let project_name = &project_info.name;
    let _project_path = &project_info.path;
    let _project_repo_url = &project_info.repo_url;

    column![
        text!("{}", project_name).width(iced::Length::Fill).align_x(iced::alignment::Horizontal::Center),
        button("<-").on_press(Message::BackToMainPageFromProjectPage)
    ].into()
}