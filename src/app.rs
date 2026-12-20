use iced::{Element, Task, window};
use iced::widget::{container, text, scrollable};
use crate::message::Message;
use crate::views::main_page::main_page;
use crate::views::project_page::project_page;
use crate::views::setup_page::setup_page;
use crate::data_handel::storage::{write_config, load_config};
use crate::data_handel::entry::ProjectEntry;
use crate::github_data::github_repo_info::GitHubRepoInfo;
use crate::github_data::repository::{detect_username_reponame, fetch_repo_info};
use crate::github_data::github_commit_info::GitHubCommitInfo;
use crate::github_data::commit::fetch_latest_commit;

enum Page {
    Main,
    Project
}

pub struct RepoOverview {
    setup_window: Option<window::Id>,
    main_window: Option<window::Id>,
    selected_directory: Option<std::path::PathBuf>,
    repo_url: String,
    project_info: Vec<ProjectEntry>,
    current_page_on_main: Page,
    selected_project_see_info: Option<usize>,
    github_info: Option<GitHubRepoInfo>,
    github_load: bool,
    github_error: Option<String>,
    latest_commit_github_info: Option<GitHubCommitInfo>,
    latest_commit_github_load: bool,
    latest_commit_github_error: Option<String>,
    active_github_request_id: u64,
}

pub fn new() -> (RepoOverview, Task<Message>) {
    let (id, task) = iced::window::open(window::Settings::default());

    let state = RepoOverview {
        setup_window: None,
        main_window: Some(id),
        selected_directory: None,
        repo_url: String::new(),
        project_info: load_config().expect("FAILED TO LOAD CONFIG FILES"),
        current_page_on_main: Page::Main,
        selected_project_see_info: None,
        github_info: None,
        github_load: false,
        github_error: None,
        latest_commit_github_info: None,
        latest_commit_github_load: false,
        latest_commit_github_error: None,
        active_github_request_id: 0,
    };

    (state, task.discard())
}

pub fn update(state: &mut RepoOverview, message: Message) -> Task<Message> {
    match message {
        Message::WindowClosed(id) => {
            if state.main_window == Some(id) {
                iced::exit()
            } else if state.setup_window == Some(id) {
                state.setup_window = None;
                Task::none()
            } else {
                Task::none()
            }
        }

        Message::OpenSetup => {
            if state.setup_window.is_none() {
                let (id, task) = window::open(window::Settings::default());
                task.map(Message::SetupWindowOpened)
            } else {
                Task::none()
            }
        }

        Message::SetupWindowOpened(id) => {
            state.setup_window = Some(id);
            Task::none()
        }

        Message::CloseSetup => {
            if let Some(id) = state.setup_window {
                window::close(id)
            } else {
                Task::none()
            }
        }

        Message::OpenProject(index) => {
            state.selected_project_see_info = Some(index);
            state.current_page_on_main = Page::Project;
            state.github_info = None;
            state.github_load = true;
            state.github_error = None;
            state.latest_commit_github_info = None;
            state.latest_commit_github_load = true;
            state.latest_commit_github_error = None;
            state.active_github_request_id += 1;
            let request_id = state.active_github_request_id;

            let project = &state.project_info[index];

            let (owner, repo_name) = match detect_username_reponame(project.repo_url.clone()) {
                Ok(data) => data,
                Err(error) => {
                    println!("Github Error: {error}"); //debug mode
                    state.github_load = false;
                    state.github_error = Some(error);
                    state.latest_commit_github_load = false;
                    return Task::none();
                }
            };

            Task::perform(
                fetch_repo_info(owner, repo_name),
                move |result| Message::GithubInfoLoaded(
                    request_id,
                    result.map_err(|error| error.to_string())
                )
            )
        }

        Message::BackToMainPageFromProjectPage => {
            state.current_page_on_main = Page::Main;
            Task::none()
        }

        Message::BrowseFolder => {
            Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                    .pick_folder()
                    .await
                    .map(|handle| handle.path().to_path_buf())
                },
                |path| Message::DirSelected(path)
            )
        }

        Message::DirSelected(path) => {
            if let Some(path) = path {
                state.selected_directory = Some(path);
                Task::none()
            } else {
                Task::none()
            }
        }

        Message::RepoUrlChange(value) => {
            state.repo_url = value;
            Task::none()
        }

        Message::GithubInfoLoaded(request_id, result) => {
            if request_id != state.active_github_request_id {
                return Task::none();
            }

            state.github_load = false;

            match result {
                Ok(info) => {
                    let default_branch = info.default_branch.clone();

                    state.github_info = Some(info);

                    let Some(index) = state.selected_project_see_info else {
                        return Task::none();
                    };

                    let project = &state.project_info[index];

                    let (owner, repo_name) = match detect_username_reponame(project.repo_url.clone()) {
                        Ok(data) => data,
                        Err(error) => {
                            state.latest_commit_github_load = false;
                            state.latest_commit_github_error = Some(error);
                            return Task::none();
                        }
                    };

                    Task::perform(
                        fetch_latest_commit(owner, repo_name, default_branch),
                        move |result| Message::LatestCommitGithubInfoLoaded(
                            request_id,
                            result
                        )
                    )
                }

                Err(error) => {
                    state.github_error = Some(error);
                    state.latest_commit_github_load = false;
                    Task::none()
                }
            }
        }

        Message::LatestCommitGithubInfoLoaded(request_id, result) => {
            if request_id != state.active_github_request_id {
                return Task::none();
            }

            state.latest_commit_github_load = false;

            match result {
                Ok(info) => {
                    state.latest_commit_github_info = Some(info);
                }
                Err(error) => {
                    state.latest_commit_github_error = Some(error);
                }
            }

            Task::none()
        }

        Message::CloseSetupViaDoneButton => {
            if let Some(id) = state.setup_window {
                if let Some(path) = &state.selected_directory {
                    if let (Some(file_name), Some(writein)) = (
                        path.file_name().and_then(|name| name.to_str()),
                        path.to_str(),
                    ) {
                        let filename = format!("projects/{}.conf", file_name);
                        let contents = format!("{}\n{}", writein, state.repo_url);

                        match write_config(&contents, &filename) {
                            Ok(()) => {
                                state.project_info = match load_config() {
                                    Ok(projects) => projects,
                                    Err(error) => {
                                        eprintln!("Failed to load configs: {error}");
                                        state.project_info.clone()
                                    }
                                };
                                window::close(id)
                            },
                            Err(error) => {
                                eprintln!("Failed to save config: {error}");
                                Task::none()
                            }
                        }
                    } else {
                        Task::none()
                    }
                } else {
                    Task::none()
                }
            } else {
                Task::none()
            }
        }
    }
}

pub fn view(state: &RepoOverview, window: window::Id) -> Element<'_, Message> {
    match state.main_window {
        Some(id) if id == window => {
            scrollable(
                match state.current_page_on_main {
                    Page::Main => main_page(&state.project_info),
                    Page::Project => {
                        if let Some(index) = state.selected_project_see_info {
                            if let Some(project) = state.project_info.get(index) {
                                project_page(project, state.github_info.as_ref(), state.github_load, state.github_error.as_ref(), state.latest_commit_github_info.as_ref(), state.latest_commit_github_load, state.latest_commit_github_error.as_ref())
                            } else {
                                text("Project Not Found").into()
                            }
                        } else {
                            text("Project Not Found").into()
                        }
                    },
                }
            ).into()
        },

        _ => {
            match state.setup_window {
                Some(id) if id == window => setup_page(state.selected_directory.as_deref(), &state.repo_url),

                _ => container(
                    text("Unknown window")
                ).into(),
            }
        }
    }
}

pub fn subscription(_state: &RepoOverview) -> iced::Subscription<Message> {
    window::close_events().map(Message::WindowClosed)
}