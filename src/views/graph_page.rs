use crate::style;
use iced::{
    Element, Length, Point, Rectangle, Renderer, Theme, mouse,
    widget::{button, canvas, column, container, row, text},
};

use std::collections::HashMap;

use crate::git_data::graph::{CommitGraph, GraphPoint};
use crate::message::Message;

const VERTICAL_SCALE: f64 = 0.9;
const GRAPH_PADDING: f64 = 80.0;

struct GraphCanvas<'a> {
    graph: &'a CommitGraph,
}

impl<Message> canvas::Program<Message> for GraphCanvas<'_> {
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

        if self.graph.nodes.is_empty() {
            return vec![frame.into_geometry()];
        }

        let min_x = self
            .graph
            .nodes
            .iter()
            .map(|node| node.x)
            .fold(f64::INFINITY, f64::min);

        let max_x = self
            .graph
            .nodes
            .iter()
            .map(|node| node.x)
            .fold(f64::NEG_INFINITY, f64::max);

        let min_y = self
            .graph
            .nodes
            .iter()
            .map(|node| node.y)
            .fold(f64::INFINITY, f64::min);

        let max_y = self
            .graph
            .nodes
            .iter()
            .map(|node| node.y)
            .fold(f64::NEG_INFINITY, f64::max);

        let graph_width = (max_x - min_x).max(1.0);

        let available_width = (bounds.width as f64 - GRAPH_PADDING).max(1.0);
        let scale = (available_width / graph_width).min(1.0);

        let offset_x = (bounds.width as f64 - graph_width * scale) / 2.0;
        let offset_y = 40.0;

        let transform = |x: f64, y: f64| {
            Point::new(
                ((x - min_x) * scale + offset_x) as f32,
                ((y - min_y) * scale * VERTICAL_SCALE + offset_y) as f32,
            )
        };

        let node_positions: HashMap<_, _> = self
            .graph
            .nodes
            .iter()
            .map(|node| (node.commit_id, transform(node.x, node.y)))
            .collect();

        let palette = theme.palette();
        let edge_color = palette.text;
        let node_color = palette.primary;

        for edge in &self.graph.edges {
            let mut route: Vec<Point> = edge
                .points
                .iter()
                .map(|point: &GraphPoint| transform(point.x, point.y))
                .collect();

            if route.len() < 2 {
                route.clear();

                if let Some(point) = node_positions.get(&edge.from) {
                    route.push(*point);
                }

                if let Some(point) = node_positions.get(&edge.to) {
                    route.push(*point);
                }
            }

            if route.len() >= 2 {
                if let Some(start) = node_positions.get(&edge.from) {
                    route.insert(0, *start);
                }

                if let Some(end) = node_positions.get(&edge.to) {
                    route.push(*end);
                }
            }

            for segment in route.windows(2) {
                let path = canvas::Path::line(segment[0], segment[1]);

                frame.stroke(
                    &path,
                    canvas::Stroke::default()
                        .with_color(edge_color)
                        .with_width(0.3),
                );
            }
        }

        for node in &self.graph.nodes {
            let position = transform(node.x, node.y);

            let circle = canvas::Path::circle(position, 8.0);
            frame.fill(&circle, node_color);

            let short_id = node.commit_id.to_string();
            let short_id = &short_id[..7];

            let commit_id = canvas::Text {
                content: format!("{short_id}…"),
                position: Point::new(position.x - 100.0, position.y - 7.0),
                color: palette.text,
                size: iced::Pixels(12.0),
                ..canvas::Text::default()
            };

            let message = canvas::Text {
                content: truncate_message(&node.message, 28),
                position: Point::new(position.x + 16.0, position.y - 7.0),
                color: palette.text,
                size: iced::Pixels(13.0),
                ..canvas::Text::default()
            };

            frame.fill_text(commit_id);
            frame.fill_text(message);
        }

        vec![frame.into_geometry()]
    }
}

fn truncate_message(message: &str, max_chars: usize) -> String {
    let message = message.lines().next().unwrap_or("");

    if message.chars().count() > max_chars {
        format!("{}...", message.chars().take(max_chars).collect::<String>())
    } else {
        message.to_string()
    }
}

pub fn commit_graph_page<'a>(graph: &'a CommitGraph) -> Element<'a, Message> {
    let min_y = graph
        .nodes
        .iter()
        .map(|node| node.y)
        .fold(f64::INFINITY, f64::min);

    let max_y = graph
        .nodes
        .iter()
        .map(|node| node.y)
        .fold(f64::NEG_INFINITY, f64::max);

    let graph_height = if graph.nodes.is_empty() {
        600.0
    } else {
        ((max_y - min_y) * VERTICAL_SCALE + GRAPH_PADDING) as f32
    };

    let header = row![
        button("← Back")
            .on_press(Message::BackToMainPage)
            .style(style::buttons::back_button_style),
        column![
            text("Commit Graph").size(28),
            text(format!(
                "{} commits  •  {} connections",
                graph.nodes.len(),
                graph.edges.len()
            ))
            .size(14),
        ]
        .spacing(6),
    ]
    .spacing(16)
    .align_y(iced::Alignment::Center);

    let graph_canvas = canvas::Canvas::new(GraphCanvas { graph })
        .width(Length::Fill)
        .height(Length::Fixed(graph_height));

    column![
        header,
        container(graph_canvas)
            .width(Length::Fill)
            .height(Length::Fixed(graph_height)),
    ]
    .spacing(20)
    .padding(24)
    .width(Length::Fill)
    .into()
}
