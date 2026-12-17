use iced::widget::{column, text, button};
use iced::Element;
use crate::data_handel::entry::ProjectEntry;
use crate::message::Message;
use crate::git_data::branch::{get_all_branches, get_current_branch};
use crate::git_data::commit::{get_last_commit_oid_description, get_commits_amount};
use git2::Repository;

pub fn project_page(project_info: &ProjectEntry) -> Element<'_, Message> {
    let project_name = &project_info.name;
    let project_path = &project_info.path;
    let _project_repo_url = &project_info.repo_url;

    let mut git_content = Vec::new();

    match Repository::open(project_path) {
        Ok(repo) => {
            let current_branch = match get_current_branch(&repo) {
                Ok(branch) => format!("Current branch: {}", branch),
                Err(error) => format!("Git error: {}", error), //debug mode
            };

            let all_branches = match get_all_branches(&repo) {
                Ok(branches) => format!("All branches: {}", branches.join(", ")),
                Err(error) => format!("Git error: {}", error), //debug mode
            };

            git_content.push(current_branch);
            git_content.push(all_branches);

            match get_last_commit_oid_description(&repo) {
                Ok((commit_oid, commit_description)) => {
                    git_content.push(format!("Latest commit: {}", commit_oid));
                    git_content.push(format!("Latest commit description: {}", commit_description));
                },

                Err(error) => git_content.push(format!("Git error: {}", error)) //debug mode
            }

            match get_commits_amount(&repo) {
                Ok(count) => git_content.push(format!("{} Commits on this repository", count)),
                Err(error) => git_content.push(format!("Git error: {}", error)) //debug mode,
            }
        }

        Err(error) => {
            git_content.push(format!("Could not open Git repository: {}", error)); //debug mode
        }
    }

    let mut page = column![
        text!("{}", project_name).width(iced::Length::Fill).align_x(iced::alignment::Horizontal::Center),
        button("<-").on_press(Message::BackToMainPageFromProjectPage),
    ];

    for item in git_content {
        page = page.push(text(item));
    }

    page.into()
}