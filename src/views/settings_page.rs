use crate::app::CurrentTheme;
use crate::message::Message;
use crate::style;
use iced::widget::{Space, button, column, container, row, text, text_input};
use iced::{Border, Color, Element, Length, alignment};

fn theme_preview<'a>(
    name: &'static str,
    background: Color,
    surface: Color,
    text_color: Color,
    accent: Color,
    selected: bool,
    message: Message,
) -> Element<'a, Message> {
    let border_color = if selected {
        accent
    } else {
        Color::from_rgb(0.45, 0.45, 0.45)
    };

    let selected_mark = if selected {
        text("✓").size(16).color(accent)
    } else {
        text("").size(16)
    };

    let preview_content = column![
        row![
            text(name).size(15).color(text_color),
            Space::new().width(Length::Fill),
            selected_mark,
        ]
        .align_y(alignment::Vertical::Center),
        container(
            column![
                row![
                    text("Project-lens").size(11).color(text_color),
                    Space::new().width(Length::Fill),
                    text("●").size(10).color(accent),
                ]
                .align_y(alignment::Vertical::Center),
                container(Space::new().height(5))
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(accent.into()),
                        ..Default::default()
                    }),
                row![
                    text("Repository").size(9).color(text_color),
                    Space::new().width(Length::Fill),
                    text("main").size(9).color(accent),
                ]
                .align_y(alignment::Vertical::Center),
            ]
            .spacing(8)
        )
        .padding(10)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(surface.into()),
            border: Border {
                radius: 7.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }),
    ]
    .spacing(12);

    button(
        container(preview_content)
            .padding(12)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(background.into()),
                ..Default::default()
            }),
    )
    .width(Length::Fill)
    .padding(0)
    .on_press(message)
    .style(move |_theme, _status| button::Style {
        background: Some(background.into()),
        text_color,
        border: Border {
            color: border_color,
            width: if selected { 2.0 } else { 1.0 },
            radius: 12.0.into(),
        },
        ..Default::default()
    })
    .into()
}

pub fn settings_page<'a>(
    api: &'a String,
    api_configured: bool,
    current_theme: CurrentTheme,
) -> Element<'a, Message> {
    let header = iced::widget::stack![
        container(
            text("Project-lens")
                .size(30)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center)
        )
        .width(Length::Fill),
        row![
            button("←")
                .on_press(Message::BackToMainPage)
                .padding([6, 12])
                .style(style::buttons::back_button_style),
            Space::new().width(Length::Fill),
        ]
        .align_y(alignment::Vertical::Center),
    ]
    .width(Length::Fill);

    let api_status = if api_configured {
        text("API Key Status: Configured")
    } else {
        text("API Key Status: Not configured")
    };

    let api_card = container(
        column![
            text("API Configuration").size(20),
            text("Manage your OpenRouter API key.").size(12),
            api_status.size(14),
            text("API Key").size(14),
            text_input("Enter a new API key", api)
                .on_input(Message::ApiChanged)
                .on_paste(Message::ApiChanged)
                .secure(true)
                .width(Length::Fill),
            row![
                button("Save Key")
                    .padding([10, 18])
                    .on_press(Message::SaveApiKey)
                    .style(style::buttons::default_button_style),
                Space::new().width(Length::Fill),
                button("Delete Key")
                    .padding([10, 18])
                    .on_press(Message::DeleteApiKey)
                    .style(style::buttons::back_button_style),
            ]
            .align_y(alignment::Vertical::Center),
        ]
        .spacing(12),
    )
    .padding(20)
    .width(Length::Fill)
    .style(style::cards::project_card_style);

    let theme_card = container(
        column![
            text("Appearance").size(20),
            text("Choose your preferred application theme.").size(12),
            row![
                theme_preview(
                    "Light",
                    Color::from_rgb(0.94, 0.93, 0.90),
                    Color::from_rgb(0.98, 0.97, 0.94),
                    Color::from_rgb(0.20, 0.22, 0.25),
                    Color::from_rgb(0.75, 0.39, 0.23),
                    current_theme == CurrentTheme::LightTheme,
                    Message::SetLightTheme,
                ),
                theme_preview(
                    "Dark",
                    Color::from_rgb(0.125, 0.176, 0.263),
                    Color::from_rgb(0.09, 0.13, 0.19),
                    Color::from_rgb(0.90, 0.93, 0.97),
                    Color::from_rgb(0.54, 0.71, 0.97),
                    current_theme == CurrentTheme::DarkTheme,
                    Message::SetDarkTheme,
                ),
            ]
            .spacing(12),
            row![
                theme_preview(
                    "GitHub",
                    Color::from_rgb(0.051, 0.067, 0.090),
                    Color::from_rgb(0.09, 0.11, 0.15),
                    Color::from_rgb(0.90, 0.93, 0.95),
                    Color::from_rgb(0.18, 0.51, 0.97),
                    current_theme == CurrentTheme::GithubTheme,
                    Message::SetGithubTheme,
                ),
                theme_preview(
                    "Hacker",
                    Color::from_rgb(0.015, 0.025, 0.020),
                    Color::from_rgb(0.035, 0.055, 0.040),
                    Color::from_rgb(0.72, 0.96, 0.77),
                    Color::from_rgb(0.20, 1.0, 0.42),
                    current_theme == CurrentTheme::HackerTheme,
                    Message::SetHackerTheme,
                ),
            ]
            .spacing(12),
            row![
                theme_preview(
                    "Midnight",
                    Color::from_rgb(0.035, 0.055, 0.095),
                    Color::from_rgb(0.07, 0.10, 0.16),
                    Color::from_rgb(0.85, 0.89, 0.96),
                    Color::from_rgb(0.43, 0.60, 0.95),
                    current_theme == CurrentTheme::MidnightTheme,
                    Message::SetMidnightTheme,
                ),
                theme_preview(
                    "Cyberpunk",
                    Color::from_rgb(0.063, 0.043, 0.122), // Background
                    Color::from_rgb(0.10, 0.07, 0.18),    // Surface
                    Color::from_rgb(0.957, 0.937, 1.0),   // Text
                    Color::from_rgb(1.0, 0.180, 0.592),   // Accent
                    current_theme == CurrentTheme::CyberpunkTheme,
                    Message::SetCyberpunkTheme,
                ),
            ]
            .spacing(12),
        ]
        .spacing(16),
    )
    .padding(20)
    .width(Length::Fill)
    .style(style::cards::project_card_style);

    column![
        header,
        text("Settings").size(24),
        text("Manage your application settings.").size(12),
        api_card,
        theme_card,
    ]
    .spacing(16)
    .padding(32)
    .into()
}
