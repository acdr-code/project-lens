use crate::message::Message;
use crate::style;
use iced::Element;
use iced::widget::{Space, button, column, container, row, text, text_input};
use iced::{Length, alignment};

pub fn settings_page<'a>(api: &'a String, api_configured: bool) -> Element<'a, Message> {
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
            text("Customize the application appearance.").size(12),
            text("Theme").size(14),
            row![
                button("Dark")
                    .padding([10, 20])
                    .on_press(Message::SetDarkTheme)
                    .style(style::buttons::default_button_style),
                button("Light")
                    .padding([10, 20])
                    .on_press(Message::SetLightTheme)
                    .style(style::buttons::default_button_style),
            ]
            .spacing(12),
        ]
        .spacing(12),
    )
    .padding(20)
    .width(Length::Fill)
    .style(style::cards::project_card_style);

    column![
        header,
        text("Settings").size(24),
        text("Manage your application settings.").size(12),
        api_card,
        theme_card
    ]
    .spacing(16)
    .padding(32)
    .into()
}
