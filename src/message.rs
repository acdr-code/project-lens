#[derive(Debug, Clone)]
pub enum Message{
    OpenSetup,
    CloseSetup,
    SetupWindowOpened(iced::window::Id),
    SetupWindowClosed(iced::window::Id),
}