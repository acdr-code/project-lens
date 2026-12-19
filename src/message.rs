use crate::github_data::github_repo_info::GitHubRepoInfo;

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

    GithubInfoLoaded(Result<GitHubRepoInfo, String>)
}