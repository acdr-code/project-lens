use crate::data_handel::entry::ProjectEntry;
use crate::github_data::language_data::LanguageInfo;
use crate::message::Message;
use crate::style;

use iced::{
    Alignment, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, alignment, mouse,
    widget::{Space, button, canvas, column, container, row, text},
};

use std::f32::consts::TAU;

struct LanguageCharts<'a> {
    languages: &'a [LanguageInfo],
}

impl<Message> canvas::Program<Message> for LanguageCharts<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        if self.languages.is_empty() {
            return vec![frame.into_geometry()];
        }

        let colors = style::language_graph_style::language_colors(theme);
        let text_color = theme.palette().text;

        let center = Point::new(bounds.width * 0.20, bounds.height / 2.0);
        let radius = (bounds.height * 0.32).min(68.0);

        let mut start_angle = -TAU / 4.0;

        for (index, language) in self.languages.iter().enumerate() {
            let sweep = TAU * language.percentage as f32 / 100.0;

            if sweep <= 0.0 {
                continue;
            }

            let mut builder = canvas::path::Builder::new();
            builder.move_to(center);

            let segments = ((sweep.abs() / TAU) * 120.0).ceil().max(2.0) as usize;

            for step in 0..=segments {
                let angle = start_angle + sweep * step as f32 / segments as f32;

                builder.line_to(Point::new(
                    center.x + radius * angle.cos(),
                    center.y + radius * angle.sin(),
                ));
            }

            builder.close();

            frame.fill(&builder.build(), colors[index % colors.len()]);
            start_angle += sweep;
        }

        let max_bytes = self
            .languages
            .iter()
            .map(|language| language.bytes)
            .max()
            .unwrap_or(1)
            .max(1);

        let chart_left = bounds.width * 0.43;
        let chart_width = (bounds.width - chart_left - 24.0).max(1.0);

        let row_height = 40.0;
        let bar_height = 10.0;

        for (index, language) in self.languages.iter().enumerate() {
            let y = 12.0 + index as f32 * row_height;
            let color = colors[index % colors.len()];

            frame.fill_text(canvas::Text {
                content: truncate_language_name(&language.name, 22),
                position: Point::new(chart_left, y),
                color: text_color,
                size: iced::Pixels(12.0),
                ..canvas::Text::default()
            });

            frame.fill_text(canvas::Text {
                content: format!("{:.1}%", language.percentage),
                position: Point::new(bounds.width - 55.0, y),
                color: text_color,
                size: iced::Pixels(11.0),
                ..canvas::Text::default()
            });

            let background = canvas::Path::rectangle(
                Point::new(chart_left, y + 19.0),
                Size::new(chart_width, bar_height),
            );

            frame.fill(
                &background,
                Color::from_rgba(text_color.r, text_color.g, text_color.b, 0.12),
            );

            let width = chart_width * language.bytes as f32 / max_bytes as f32;

            let bar = canvas::Path::rectangle(
                Point::new(chart_left, y + 19.0),
                Size::new(width, bar_height),
            );

            frame.fill(&bar, color);
        }

        vec![frame.into_geometry()]
    }
}

fn truncate_language_name(name: &str, max_chars: usize) -> String {
    if name.chars().count() > max_chars {
        format!("{}...", name.chars().take(max_chars).collect::<String>())
    } else {
        name.to_string()
    }
}

struct DashedDivider;

impl<Message> canvas::Program<Message> for DashedDivider {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let color = theme.palette().text;

        let dash_height: f32 = 5.0;
        let gap = 5.0;
        let center_x = bounds.width / 2.0;

        let mut y = 0.0;

        while y < bounds.height {
            let height = dash_height.min(bounds.height - y);

            let dash =
                canvas::Path::line(Point::new(center_x, y), Point::new(center_x, y + height));

            frame.stroke(
                &dash,
                canvas::Stroke::default()
                    .with_color(Color::from_rgba(color.r, color.g, color.b, 0.35))
                    .with_width(1.0),
            );

            y += dash_height + gap;
        }

        vec![frame.into_geometry()]
    }
}

pub fn main_page<'a>(
    projects: &'a [ProjectEntry],
    language_info: Option<&'a [LanguageInfo]>,
    language_loading: bool,
    language_error: Option<&'a str>,
) -> Element<'a, Message> {
    let mut project_list: iced::widget::Column<'_, Message> = iced::widget::Column::new();

    for (index, project) in projects.iter().enumerate() {
        let project_information = column![
            row![
                text("PROJECT").size(10),
                Space::new().width(Length::Fill),
                text(format!("#{:02}", index + 1)).size(11),
            ]
            .align_y(Alignment::Center),
            text(&project.name).size(20),
            column![
                text("DIRECTORY").size(10),
                text(project.path.display().to_string())
                    .font(iced::Font::MONOSPACE)
                    .size(12),
            ]
            .spacing(5),
            column![
                text("GITHUB REPOSITORY").size(10),
                text(&project.repo_url).font(iced::Font::MONOSPACE).size(12),
            ]
            .spacing(5),
        ]
        .spacing(12)
        .width(Length::Fill);

        let open_button = button(
            container(
                text("→")
                    .size(27)
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_y(Length::Fill),
        )
        .on_press(Message::OpenProject(index))
        .style(style::buttons::default_button_style)
        .width(Length::Fixed(48.0))
        .height(Length::Fill);

        let project_card = container(
            row![
                project_information,
                canvas(DashedDivider)
                    .width(Length::Fixed(14.0))
                    .height(Length::Fill),
                open_button,
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .padding(18)
        .width(Length::Fill)
        .style(style::cards::project_card_style);

        project_list = project_list.push(project_card);
    }

    let header = iced::widget::stack![
        container(
            text("Project-lens")
                .size(30)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center)
        )
        .width(Length::Fill),
        row![
            button("⚙")
                .on_press(Message::OpenSettings)
                .padding([6, 12])
                .style(style::buttons::back_button_style),
            Space::new().width(Length::Fill),
        ]
        .align_y(Alignment::Center),
    ]
    .width(Length::Fill);

    let language_content: Element<'_, Message> = if language_loading {
        text("Loading language statistics...").into()
    } else if let Some(error) = language_error {
        text(format!("Failed to load languages: {error}")).into()
    } else if let Some(languages) = language_info {
        if languages.is_empty() {
            text("No language data available").into()
        } else {
            let chart_height = (languages.len() as f32 * 40.0 + 24.0).max(180.0);

            canvas::Canvas::new(LanguageCharts { languages })
                .width(Length::Fill)
                .height(Length::Fixed(chart_height))
                .into()
        }
    } else {
        text("Language statistics are not loaded yet").into()
    };

    let language_card =
        container(column![text("Language Distribution").size(20), language_content,].spacing(14))
            .padding(20)
            .width(Length::Fill)
            .style(style::cards::project_card_style);

    let add_project_button = button(
        row![text("＋").size(22), text("Add Project").size(15),]
            .spacing(8)
            .align_y(Alignment::Center),
    )
    .on_press(Message::OpenSetup)
    .style(style::buttons::add_project_button_style)
    .padding(14)
    .width(Length::Fill);

    column![
        header,
        text("Lens for your projects | Get all of your project data and info in one place")
            .size(12)
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Center),
        language_card,
        project_list.spacing(12),
        add_project_button,
    ]
    .spacing(18)
    .padding(32)
    .width(Length::Fill)
    .into()
}
