use crate::github_data::github_repo_info::GitHubRepoInfo;
use crate::github_data::github_commit_info::GitHubCommitInfo;

#[derive(Debug, Clone)]
pub enum Message{
    OpenSetup,

    CloseSetup,

    CloseSetupViaDoneButton,

    OpenProject(usize),

    BackToMainPageFromProjectPage,
    
    SetupWindowOpened(iced::window::Id),

    SetupWindowClosed(iced::window::Id),

    BrowseFolder,

    DirSelected(Option<std::path::PathBuf>),

    RepoUrlChange(String),

    GithubInfoLoaded(u64, Result<GitHubRepoInfo, String>),

    LatestCommitGithubInfoLoaded(u64, Result<GitHubCommitInfo, String>),
}