#[derive(Debug, Clone)]
pub enum Message{
    OpenSetup,
    CloseSetup,
    BrowseFolder,
    DirSelected(Option<std::path::PathBuf>),
    SetupWindowOpened(iced::window::Id),
    SetupWindowClosed(iced::window::Id),
}