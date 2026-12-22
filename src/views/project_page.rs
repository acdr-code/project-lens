use crate::data_handel::entry::ProjectEntry;
use crate::git_data::branch::{get_all_branches, get_current_branch};
use crate::git_data::commit::{get_commits_amount, get_last_commit_oid_description};
use crate::github_data::github_commit_info::GitHubCommitInfo;
use crate::github_data::github_repo_info::GitHubRepoInfo;
use crate::message::Message;
use crate::style;
use git2::Repository;
use iced::Element;
use iced::widget::{Space, button, column, container, row, rule, text};
use iced::{Length, alignment};

pub fn project_page<'a>(
    project_info: &'a ProjectEntry,
    github_info: Option<&'a GitHubRepoInfo>,
    github_loading: bool,
    github_error: Option<&'a String>,
    latest_github_commit_info: Option<&'a GitHubCommitInfo>,
    latest_github_commit_loading: bool,
    latest_github_commit_error: Option<&'a String>,
    ai_info: Option<&'a String>,
    ai_load: bool,
    ai_error: Option<&'a String>,
) -> Element<'a, Message> {
    let project_name = &project_info.name;
    let project_path = &project_info.path;
    let mut current_branch = "Unknown".to_string();
    let mut all_branches = Vec::new();
    let mut local_commit_sha = "Unknown".to_string();
    let mut local_commit_message = "Unknown".to_string();
    let mut commits_count = 0;

    match Repository::open(project_path) {
        Ok(repo) => {
            current_branch = get_current_branch(&repo).unwrap_or_else(|_| "Unknown".to_string());
            all_branches = get_all_branches(&repo).unwrap_or_default();
            if let Ok((sha, message)) = get_last_commit_oid_description(&repo) {
                local_commit_sha = sha;
                local_commit_message = message;
            }
            commits_count = get_commits_amount(&repo).unwrap_or(0);
        }
        Err(_) => {}
    }

    let header = iced::widget::stack![
        container(
            text(project_name)
                .size(30)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center)
        )
        .width(Length::Fill),
        row![
            button("←")
                .on_press(Message::BackToMainPage)
                .padding([6, 12])
                .style(style::buttons::back_button_style),
            Space::new().width(Length::Fill),
        ]
        .align_y(alignment::Vertical::Center),
    ]
    .width(Length::Fill);

    let git_card = container(
        column![
            text("LOCAL GIT").size(12),
            row![
                column![
                    text("Current Branch").size(12),
                    text(current_branch).size(18)
                ],
                column![
                    text("Total Commits").size(12),
                    text(commits_count.to_string()).size(24)
                ],
            ]
            .spacing(40),
            rule::horizontal(1),
            text("Latest Local Commit").size(14),
            text(local_commit_message).size(16),
            text(format!("SHA: {}", local_commit_sha)).size(11),
            rule::horizontal(1),
            text(format!("Branches: {}", all_branches.join(", "))).size(12),
        ]
        .spacing(16),
    )
    .padding(18)
    .width(Length::Fill)
    .style(style::cards::project_card_style);

    let github_content = if github_loading {
        column![text("Loading GitHub information...")]
    } else if let Some(_error) = github_error {
        column![text("Failed to load GitHub repository information.")]
    } else if let Some(info) = github_info {
        column![
            row![
                column![
                    text("Forks").size(12),
                    text(
                        info.forks_count
                            .map_or("Error".to_string(), |count| count.to_string())
                    )
                    .size(24)
                ],
                column![
                    text("Open Issues + PRs").size(12),
                    text(
                        info.issue_count
                            .map_or("Error".to_string(), |count| count.to_string())
                    )
                    .size(24)
                ],
            ]
            .spacing(40),
            rule::horizontal(1),
            row![
                column![
                    text("Default Branch").size(12),
                    text(info.default_branch.as_deref().unwrap_or("Unknown")).size(16)
                ],
                column![
                    text("Size").size(12),
                    text(format!("{} KB", info.size_kb.unwrap_or(0))).size(16)
                ],
            ]
            .spacing(40),
            rule::horizontal(1),
            text(format!(
                "Last Repository Update: {}",
                info.last_update.as_deref().unwrap_or("Unknown")
            ))
            .size(12),
        ]
        .spacing(16)
    } else {
        column![text("GitHub information not available")]
    };

    let github_card =
        container(column![text("GITHUB REPOSITORY").size(12), github_content].spacing(16))
            .padding(18)
            .width(Length::Fill)
            .style(style::cards::project_card_style);

    let latest_commit_content = if latest_github_commit_loading {
        column![text("Loading latest remote commit...")]
    } else if let Some(_error) = latest_github_commit_error {
        column![text("Failed to load GitHub repository information.")]
    } else if let Some(info) = latest_github_commit_info {
        column![
            text(&info.description).size(16),
            rule::horizontal(1),
            text(format!("Author: {}", info.author)).size(13),
            text(format!("Date: {}", info.date)).size(12),
            rule::horizontal(1),
            text(format!("SHA: {}", info.sha)).size(11),
        ]
        .spacing(12)
    } else {
        column![text("Latest remote commit information not available")]
    };

    let latest_commit_card = container(column![
        text("LATEST REMOTE COMMIT").size(12),
        latest_commit_content,
    ])
    .padding(18)
    .width(Length::Fill)
    .style(style::cards::project_card_style);

    let ai_message = if ai_load {
        column![text("Loading AI-Analyze result")]
    } else if let Some(error) = ai_error {
        column![text(error)] //debug mode
    } else if let Some(info) = ai_info {
        column![text(info).size(16)].spacing(12)
    } else {
        column![text("AI analyze result is not available/not started")]
    };

    let ai_message_card = container(column![text("AI RESULT").size(12), ai_message])
        .padding(18)
        .width(Length::Fill)
        .style(style::cards::project_card_style);

    column![
        header,
        git_card,
        github_card,
        latest_commit_card,
        ai_message_card
    ]
    .spacing(30)
    .padding(32)
    .width(Length::Fill)
    .into()
}
