use crate::git_data::graph::CommitGraph;
use crate::github_data::github_commit_info::GitHubCommitInfo;
use crate::github_data::github_repo_info::GitHubRepoInfo;
use crate::github_data::language_data::LanguageInfo;

#[derive(Debug, Clone)]
pub enum Message {
    WindowClosed(iced::window::Id),

    OpenSetup,

    CloseSetup,

    CloseSetupViaDoneButton,

    OpenProject(usize),

    BackToMainPage,

    OpenGraph(usize),

    GraphLoaded(Result<CommitGraph, String>),

    LoadLanguageInfo,

    LanguageInfoLoaded(Result<Vec<LanguageInfo>, String>),

    OpenTest(usize),

    RunTest,

    TestCompleted(Result<String, String>),

    BrowseTestFile,

    TestFileSelected(Option<std::path::PathBuf>),

    OpenSettings,

    SaveApiKey,

    DeleteApiKey,

    SetDarkTheme,

    SetLightTheme,

    SetMidnightTheme,

    SetHackerTheme,

    SetGithubTheme,

    SetCyberpunkTheme,

    SetupWindowOpened(iced::window::Id),

    BrowseFolder,

    DirSelected(Option<std::path::PathBuf>),

    RepoUrlChange(String),

    ApiChanged(String),

    AICompleted(Result<String, String>),

    GithubInfoLoaded(u64, Result<GitHubRepoInfo, String>),

    LatestCommitGithubInfoLoaded(u64, Result<GitHubCommitInfo, String>),
}
