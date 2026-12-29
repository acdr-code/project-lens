use crate::ai_data::{api_handel, runpy};
use crate::data_handel::entry::ProjectEntry;
use crate::data_handel::storage::{load_config, write_config};
use crate::data_handel::theme_conf::{load_theme, save_theme};
use crate::git_data::graph::{CommitGraph, build_graph, layout_graph, walk_in_commits};
use crate::github_data::commit::fetch_latest_commit;
use crate::github_data::github_commit_info::GitHubCommitInfo;
use crate::github_data::github_repo_info::GitHubRepoInfo;
use crate::github_data::language_data::{LanguageInfo, get_all_language_info};
use crate::github_data::repository::{detect_username_reponame, fetch_repo_info};
use crate::message::Message;
use crate::test_handel::test_main::run_test;
use crate::views::graph_page::commit_graph_page;
use crate::views::main_page::main_page;
use crate::views::project_page::project_page;
use crate::views::settings_page::settings_page;
use crate::views::setup_page::setup_page;
use crate::views::sidebar::{self, SidebarSection};
use crate::views::test_page::test_page;
use iced::widget::{container, row, scrollable, text};
use iced::{Element, Length, Task, window};

fn load_commit_graph(path: std::path::PathBuf) -> Result<CommitGraph, String> {
    let repo = git2::Repository::open(path).map_err(|e| e.to_string())?;

    let commits = walk_in_commits(&repo).map_err(|e| e.to_string())?;

    let mut graph = build_graph(&commits);

    layout_graph(&mut graph).map_err(|e| e.to_string())?;

    Ok(graph)
}

enum Page {
    Main,
    Project,
    Settings,
    Graph,
    Test,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrentTheme {
    DarkTheme,
    LightTheme,
    GithubTheme,
    CyberpunkTheme,
    HackerTheme,
    MidnightTheme,
}

pub struct RepoOverview {
    setup_window: Option<window::Id>,
    main_window: Option<window::Id>,

    selected_directory: Option<std::path::PathBuf>,
    repo_url: String,
    api: String,
    api_configured: bool,

    ai_result: Option<String>,
    ai_load: bool,
    ai_error: Option<String>,

    commit_graph: Option<CommitGraph>,
    graph_load: bool,
    graph_error: Option<String>,

    language_info: Option<Vec<LanguageInfo>>,
    language_loading: bool,
    language_error: Option<String>,

    test_path: Option<std::path::PathBuf>,
    test_result: Option<String>,
    test_load: bool,

    project_info: Vec<ProjectEntry>,

    current_page_on_main: Page,
    selected_project_see_info: Option<usize>,

    current_theme: CurrentTheme,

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
        api: String::new(),
        api_configured: matches!(api_handel::get_api_key(), Ok(Some(_))),

        ai_result: None,
        ai_load: false,
        ai_error: None,

        commit_graph: None,
        graph_load: false,
        graph_error: None,

        language_info: None,
        language_loading: false,
        language_error: None,

        test_path: None,
        test_load: false,
        test_result: None,

        project_info: load_config().expect("FAILED TO LOAD CONFIG FILES"),

        current_page_on_main: Page::Main,
        selected_project_see_info: None,

        current_theme: match load_theme() {
            Some(theme) => match theme.as_str() {
                "Light" => CurrentTheme::LightTheme,
                "Dark" => CurrentTheme::DarkTheme,
                "Github" => CurrentTheme::GithubTheme,
                "Hacker" => CurrentTheme::HackerTheme,
                "Midnight" => CurrentTheme::MidnightTheme,
                "Cyberpunk" => CurrentTheme::CyberpunkTheme,
                _ => CurrentTheme::LightTheme,
            },

            None => CurrentTheme::LightTheme,
        },

        github_info: None,
        github_load: false,
        github_error: None,

        latest_commit_github_info: None,
        latest_commit_github_load: false,
        latest_commit_github_error: None,

        active_github_request_id: 0,
    };

    (
        state,
        Task::batch([task.discard(), Task::done(Message::LoadLanguageInfo)]),
    )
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

            state.ai_result = None;
            state.ai_error = None;

            state.active_github_request_id += 1;
            let request_id = state.active_github_request_id;

            let project = &state.project_info[index];
            let repo_url = project.repo_url.clone();
            let project_name = project.name.clone();

            // GitHub Task
            let github_task = match detect_username_reponame(repo_url) {
                Ok((owner, repo_name)) => {
                    Task::perform(fetch_repo_info(owner, repo_name), move |result| {
                        Message::GithubInfoLoaded(request_id, result.map_err(|e| e.to_string()))
                    })
                }
                Err(error) => {
                    state.github_load = false;
                    state.github_error = Some(error);
                    state.latest_commit_github_load = false;
                    Task::none()
                }
            };

            // AI Task
            let ai_task = match api_handel::get_api_key() {
                Ok(Some(api)) => {
                    state.ai_load = true;
                    state.ai_error = None;

                    Task::perform(
                        async move {
                            tokio::task::spawn_blocking(move || {
                                runpy::run_python(&api, &project_name)
                            })
                            .await
                            .map_err(|e| e.to_string())?
                        },
                        Message::AICompleted,
                    )
                }

                Ok(None) => {
                    state.ai_load = false;
                    state.ai_result = None;
                    state.ai_error = Some("API Key is missing".to_string());

                    Task::none()
                }

                Err(error) => {
                    state.ai_load = false;
                    state.ai_result = None;
                    state.ai_error = Some(error);

                    Task::none()
                }
            };

            Task::batch([github_task, ai_task])
        }

        Message::BackToMainPage => {
            state.current_page_on_main = Page::Main;
            Task::none()
        }

        Message::OpenGraph(index) => {
            let Some(project) = state.project_info.get(index) else {
                return Task::none();
            };

            let path = project.path.clone();

            state.current_page_on_main = Page::Graph;
            state.commit_graph = None;
            state.graph_load = true;
            state.graph_error = None;

            Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || load_commit_graph(path))
                        .await
                        .map_err(|e| e.to_string())?
                },
                Message::GraphLoaded,
            )
        }

        Message::GraphLoaded(result) => {
            state.graph_load = false;

            match result {
                Ok(graph) => {
                    for node in graph.nodes.iter().take(5) {
                        println!("Node: x={}, y={}", node.x, node.y);
                    }

                    for edge in graph.edges.iter().take(3) {
                        println!(
                            "Edge: {:?} -> {:?}, points: {}",
                            edge.from,
                            edge.to,
                            edge.points.len()
                        );
                    }
                    state.commit_graph = Some(graph);
                }
                Err(error) => {
                    println!("Graph loading failed: {error}");
                    state.graph_error = Some(error);
                }
            }

            Task::none()
        }

        Message::LoadLanguageInfo => {
            state.language_loading = true;
            state.language_error = None;

            let projects = state.project_info.clone();

            Task::perform(
                async move {
                    get_all_language_info(&projects)
                        .await
                        .map_err(|error| error.to_string())
                },
                Message::LanguageInfoLoaded,
            )
        }

        Message::LanguageInfoLoaded(result) => {
            state.language_loading = false;

            match result {
                Ok(info) => {
                    state.language_info = Some(info);
                    state.language_error = None;
                }
                Err(error) => {
                    state.language_error = Some(error);
                    state.language_info = None;
                }
            }

            Task::none()
        }

        Message::OpenTest(index) => {
            state.selected_project_see_info = Some(index);
            state.current_page_on_main = Page::Test;

            Task::none()
        }

        Message::RunTest => {
            state.test_load = true;
            state.test_result = None;

            let test_path = state
                .selected_project_see_info
                .and_then(|index| state.project_info.get(index))
                .and_then(|project| project.test_path.clone());

            match test_path {
                Some(path) => Task::perform(
                    async move {
                        let (sender, receiver) = futures::channel::oneshot::channel();

                        std::thread::spawn(move || {
                            let result = run_test(&path).map_err(|error| error.to_string());

                            let _ = sender.send(result);
                        });

                        receiver.await.unwrap_or_else(|_| {
                            Err("Test execution thread stopped unexpectedly".to_string())
                        })
                    },
                    Message::TestCompleted,
                ),

                None => Task::done(Message::TestCompleted(Err(
                    "No test file selected for this project.".to_string(),
                ))),
            }
        }

        Message::TestCompleted(result) => {
            state.test_load = false;

            state.test_result = Some(match result {
                Ok(output) => output,
                Err(error) => format!("Test Error:\n{error}"),
            });

            Task::none()
        }

        Message::BrowseTestFile => Task::perform(
            async {
                rfd::AsyncFileDialog::new()
                    .pick_file()
                    .await
                    .map(|handle| handle.path().to_path_buf())
            },
            |path| Message::TestFileSelected(path),
        ),

        Message::TestFileSelected(path) => {
            if let Some(path) = path {
                state.test_path = Some(path);
                Task::none()
            } else {
                Task::none()
            }
        }

        Message::OpenSettings => {
            state.current_page_on_main = Page::Settings;
            Task::none()
        }

        Message::BrowseFolder => Task::perform(
            async {
                rfd::AsyncFileDialog::new()
                    .pick_folder()
                    .await
                    .map(|handle| handle.path().to_path_buf())
            },
            |path| Message::DirSelected(path),
        ),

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

        Message::ApiChanged(value) => {
            state.api = value;
            Task::none()
        }

        Message::SaveApiKey => {
            match api_handel::save_api_key(&state.api) {
                Ok(()) => {
                    state.api_configured = true;
                }
                Err(error) => {
                    eprintln!("Failed to save api key: {}", error);
                }
            }

            Task::none()
        }

        Message::DeleteApiKey => {
            match api_handel::delete_api_key() {
                Ok(()) => {
                    state.api.clear();
                    state.api_configured = false;
                }
                Err(error) => {
                    eprintln!("Failed to delete api key: {}", error);
                }
            }

            Task::none()
        }

        Message::SetLightTheme => {
            state.current_theme = CurrentTheme::LightTheme;
            let _result = match save_theme("Light".to_string()) {
                Ok(()) => {}
                Err(error) => eprintln!("Failed to save theme: {}", error),
            };
            Task::none()
        }

        Message::SetDarkTheme => {
            state.current_theme = CurrentTheme::DarkTheme;
            let _result = match save_theme("Dark".to_string()) {
                Ok(()) => {}
                Err(error) => eprintln!("Failed to save theme: {}", error),
            };
            Task::none()
        }

        Message::SetMidnightTheme => {
            state.current_theme = CurrentTheme::MidnightTheme;
            let _result = match save_theme("Midnight".to_string()) {
                Ok(()) => {}
                Err(error) => eprintln!("Failed to save theme: {}", error),
            };
            Task::none()
        }

        Message::SetGithubTheme => {
            state.current_theme = CurrentTheme::GithubTheme;
            let _result = match save_theme("Github".to_string()) {
                Ok(()) => {}
                Err(error) => eprintln!("Failed to save theme: {}", error),
            };
            Task::none()
        }

        Message::SetHackerTheme => {
            state.current_theme = CurrentTheme::HackerTheme;
            let _result = match save_theme("Hacker".to_string()) {
                Ok(()) => {}
                Err(error) => eprintln!("Failed to save theme: {}", error),
            };
            Task::none()
        }

        Message::SetCyberpunkTheme => {
            state.current_theme = CurrentTheme::CyberpunkTheme;
            let _result = match save_theme("Cyberpunk".to_string()) {
                Ok(()) => {}
                Err(error) => eprintln!("Failed to save theme: {}", error),
            };
            Task::none()
        }

        Message::AICompleted(result) => {
            state.ai_load = false;

            match result {
                Ok(result) => {
                    state.ai_result = Some(result);
                }
                Err(error) => {
                    eprintln!("AI analyze failed: {}", error);
                    state.ai_error = Some(error);
                }
            }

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

                    let (owner, repo_name) =
                        match detect_username_reponame(project.repo_url.clone()) {
                            Ok(data) => data,
                            Err(error) => {
                                state.latest_commit_github_load = false;
                                state.latest_commit_github_error = Some(error);
                                return Task::none();
                            }
                        };

                    Task::perform(
                        fetch_latest_commit(owner, repo_name, default_branch),
                        move |result| Message::LatestCommitGithubInfoLoaded(request_id, result),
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
                        let test_path = state
                            .test_path
                            .as_deref()
                            .map(|path| path.to_string_lossy().into_owned())
                            .unwrap_or_default();

                        let contents = format!("{}\n{}\n{}", writein, state.repo_url, test_path);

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
                            }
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

fn project_workspace<'a>(
    state: &'a RepoOverview,
    active: SidebarSection,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    let project_name = state
        .selected_project_see_info
        .and_then(|index| state.project_info.get(index))
        .map(|project| project.name.as_str())
        .unwrap_or("Project");

    row![
        sidebar::project_sidebar(project_name, state.selected_project_see_info, active,),
        scrollable(content).width(Length::Fill).height(Length::Fill),
    ]
    .spacing(14)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

pub fn view(state: &RepoOverview, window: window::Id) -> Element<'_, Message> {
    match state.main_window {
        Some(id) if id == window => match state.current_page_on_main {
            Page::Main => scrollable(main_page(
                &state.project_info,
                state.language_info.as_deref(),
                state.language_loading,
                state.language_error.as_deref(),
            ))
            .into(),

            Page::Project => {
                let content = if let Some(index) = state.selected_project_see_info {
                    if let Some(project) = state.project_info.get(index) {
                        project_page(
                            project,
                            state.github_info.as_ref(),
                            state.github_load,
                            state.github_error.as_ref(),
                            state.latest_commit_github_info.as_ref(),
                            state.latest_commit_github_load,
                            state.latest_commit_github_error.as_ref(),
                            state.ai_result.as_ref(),
                            state.ai_load,
                            state.ai_error.as_ref(),
                        )
                    } else {
                        text("Project Not Found").into()
                    }
                } else {
                    text("Project Not Found").into()
                };

                project_workspace(state, SidebarSection::GeneralInfo, content)
            }

            Page::Graph => {
                let content = if let Some(graph) = &state.commit_graph {
                    commit_graph_page(graph)
                } else if state.graph_load {
                    text("Loading commit graph...").into()
                } else if state.graph_error.is_some() {
                    text("Failed to load commit graph. Make sure the selected folder is a valid Git repository.").into()
                } else {
                    text("No graph available").into()
                };

                project_workspace(state, SidebarSection::CommitGraph, content)
            }

            Page::Test => {
                let content = if let Some(index) = state.selected_project_see_info {
                    if let Some(project) = state.project_info.get(index) {
                        test_page(&project.name, state.test_result.as_deref(), state.test_load)
                    } else {
                        text("Project Not Found").into()
                    }
                } else {
                    text("Project Not Found").into()
                };

                project_workspace(state, SidebarSection::TestRunner, content)
            }

            Page::Settings => scrollable(settings_page(
                &state.api,
                state.api_configured,
                state.current_theme,
            ))
            .into(),
        },

        _ => match state.setup_window {
            Some(id) if id == window => setup_page(
                state.selected_directory.as_deref(),
                state.test_path.as_deref(),
                &state.repo_url,
            ),

            _ => container(text("Unknown window")).into(),
        },
    }
}

pub fn subscription(_state: &RepoOverview) -> iced::Subscription<Message> {
    window::close_events().map(Message::WindowClosed)
}

pub fn theme(state: &RepoOverview) -> iced::Theme {
    match state.current_theme {
        CurrentTheme::LightTheme => crate::style::theme::light_theme(),
        CurrentTheme::DarkTheme => crate::style::theme::dark_theme(),
        CurrentTheme::GithubTheme => crate::style::theme::github_theme(),
        CurrentTheme::MidnightTheme => crate::style::theme::midnight_theme(),
        CurrentTheme::HackerTheme => crate::style::theme::hacker_theme(),
        CurrentTheme::CyberpunkTheme => crate::style::theme::cyberpunk_theme(),
    }
}
