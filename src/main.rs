mod views;
mod app;
mod message;
mod data_handel;
mod git_data;
mod github_data;

fn main() -> iced::Result {
    iced::daemon(app::new, app::update, app::view)
    .theme(|_: &app::RepoOverview, _window| Some(iced::Theme::Light))
    .subscription(app::subscription)
    .run()
}