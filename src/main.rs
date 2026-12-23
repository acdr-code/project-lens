mod ai_data;
mod app;
mod data_handel;
mod git_data;
mod github_data;
mod message;
mod style;
mod views;

fn main() -> iced::Result {
    iced::daemon(app::new, app::update, app::view)
        .theme(|state: &app::RepoOverview, _window| Some(app::theme(state)))
        .subscription(app::subscription)
        .run()
}
