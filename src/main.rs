#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core;
mod ui;

use app::Cactus;
use iced::{Font, Size, Theme, window};

fn main() -> iced::Result {
    iced::application(Cactus::default, Cactus::update, Cactus::view)
        .title("Cactus Code")
        .theme(Theme::Dark)
        .font(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").as_slice())
        .default_font(Font::with_name("JetBrains Mono"))
        .window(window::Settings {
            size: Size::new(1200.0, 760.0),
            min_size: Some(Size::new(640.0, 420.0)),
            decorations: false,
            resizable: true,
            ..Default::default()
        })
        .centered()
        .run()
}
