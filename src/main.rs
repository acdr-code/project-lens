mod views;
mod app;
mod message;
mod data_handel;
mod git_data;
mod github_data;
mod style;

fn main() -> iced::Result {
    iced::daemon(app::new, app::update, app::view)
    .theme(|_: &app::RepoOverview, _window| Some(style::theme::app_theme()))
    .subscription(app::subscription)
    .run()
}