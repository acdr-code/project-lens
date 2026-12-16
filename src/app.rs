use iced::{Element, Task, window};
use iced::widget::{container, text};
use crate::message::Message;
use crate::views::main_page::main_page;
use crate::views::setup_page::setup_page;
use crate::data_handel::storage::{write_config, load_config};
use crate::data_handel::entry::ProjectEntry;

pub struct RepoOverview {
    setup_window: Option<window::Id>,
    main_window: Option<window::Id>,
    selected_directory: Option<std::path::PathBuf>,
    repo_url: String,
    project_info: Vec<ProjectEntry>
}

pub fn new() -> (RepoOverview, Task<Message>) {
    let (id, task) = iced::window::open(window::Settings::default());

    let state = RepoOverview {
        setup_window: None,
        main_window: Some(id),
        selected_directory: None,
        repo_url: String::new(),
        project_info: load_config().expect("FAILED TO LOAD CONFIG FILES")
    };

    (state, task.discard())
}

pub fn update(state: &mut RepoOverview, message: Message) -> Task<Message> {
    match message {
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

        Message::SetupWindowClosed(id) => {
            if state.setup_window == Some(id) {
                state.setup_window = None;
            }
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
        Some(id) if id == window => main_page(&state.project_info),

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
    window::close_events().map(Message::SetupWindowClosed)
}