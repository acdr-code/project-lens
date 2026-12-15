use iced::{Element, Task, window};
use iced::widget::{container, text};
use crate::message::Message;
use crate::views::main_page::main_page;
use crate::views::setup_page::setup_page;

pub struct RepoOverview {
    setup_window: Option<window::Id>,
    main_window: Option<window::Id>,
    selected_directory: Option<std::path::PathBuf>,
}

pub fn new() -> (RepoOverview, Task<Message>) {
    let (id, task) = iced::window::open(window::Settings::default());

    let state = RepoOverview {
        setup_window: None,
        main_window: Some(id),
        selected_directory: None,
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
    }
}

pub fn view(state: &RepoOverview, window: window::Id) -> Element<'_, Message> {
    match state.main_window {
        Some(id) if id == window => main_page(),

        _ => {
            match state.setup_window {
                Some(id) if id == window => setup_page(state.selected_directory.as_deref()),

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