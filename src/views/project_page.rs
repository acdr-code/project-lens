use iced::widget::{column, text, button};
use iced::Element;
use crate::data_handel::entry::ProjectEntry;
use crate::github_data::github_repo_info::GitHubRepoInfo;
use crate::github_data::github_commit_info::GitHubCommitInfo;
use crate::message::Message;
use crate::git_data::branch::{get_all_branches, get_current_branch};
use crate::git_data::commit::{get_last_commit_oid_description, get_commits_amount};
use git2::Repository;

pub fn project_page<'a>(project_info: &'a ProjectEntry, github_info: Option<&'a GitHubRepoInfo>, github_loading: bool, github_error: Option<&'a String>, latest_github_commit_info: Option<&'a GitHubCommitInfo>, latest_github_commit_loading: bool, latest_github_commit_error: Option<&'a String>) -> Element<'a, Message> {
    let project_name = &project_info.name;
    let project_path = &project_info.path;
    let _project_repo_url = &project_info.repo_url;

    let mut git_content = Vec::new();

    match Repository::open(project_path) { //debug mode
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

    let github_content = if github_loading {
        column![
            text("Loading GitHub information...")
        ]
    } else if let Some(error) = github_error {
        column![
            text(format!("GitHub error: {}", error)) //debug mode
        ]
    } else if let Some(info) = github_info {
        column![
            text(format!("Default branch: {}", info.default_branch.as_deref().unwrap_or("Unknown"))),
            text(format!("Forks count: {}", info.forks_count.unwrap_or(0))),
            text(format!("Open issues count: {}", info.issue_count.unwrap_or(0))),
            text(format!("Repository size: {} KB", info.size_kb.unwrap_or(0))),
            text(format!("Repository last update: {}", info.last_update.as_deref().unwrap_or("Unknown"))),
        ]
    } else {
        column![
            text("GitHub information not available")
        ]
    };

    let latest_github_commit_content = if latest_github_commit_loading {
        column![
            text("Loading Latest remote commit...")
        ]
    } else if let Some(error) = latest_github_commit_error {
        column![
            text(format!("Github error: {}", error)) //debug mode
        ]
    } else if let Some(info) = latest_github_commit_info {
        column![
            text(format!("Latest Commit SHA: {}", info.sha)),
            text(format!("Latest Commit author: {}", info.author)),
            text(format!("Latest Commit message: {}", info.description)),
            text(format!("Latest Commit date: {}", info.date)),
        ]
    } else {
        column![
            text("Latest remote commit information not available")
        ]
    };

    let mut page = column![
        text!("{}", project_name).width(iced::Length::Fill).align_x(iced::alignment::Horizontal::Center),
        button("<-").on_press(Message::BackToMainPageFromProjectPage),
        github_content,
        latest_github_commit_content
   ];

    for item in git_content {
        page = page.push(text(item));
    }

    page.into()
}