mod views;
mod app;
mod message;

fn main() -> iced::Result {
    iced::daemon(app::new, app::update, app::view)
    .theme(|_: &app::RepoOverview, _window| Some(iced::Theme::Light))
    .subscription(app::subscription)
    .run()
}