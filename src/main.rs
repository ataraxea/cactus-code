#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use iced::widget::{column, container, text};
use iced::{Alignment, Color, Element, Font, Length, Theme};

#[derive(Default)]
struct Cactus;

#[derive(Debug, Clone)]
enum Message {}

impl Cactus {
    fn update(&mut self, message: Message) {
        match message {}
    }

    fn view(&self) -> Element<'_, Message> {
        let content = column![
            text("cactus.")
                .font(Font::MONOSPACE)
                .size(48)
                .color(Color::from_rgb8(146, 188, 131)),
            text("Less weight. More code.")
                .size(14)
                .color(Color::from_rgb8(120, 132, 120)),
        ]
        .spacing(12)
        .align_x(Alignment::Center);

        container(content)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(|_| container::Style {
                background: Some(Color::from_rgb8(18, 20, 18).into()),
                ..Default::default()
            })
            .into()
    }
}

fn main() -> iced::Result {
    iced::application(Cactus::default, Cactus::update, Cactus::view)
        .title("Cactus Code")
        .theme(Theme::Dark)
        .window_size((1100.0, 720.0))
        .run()
}
