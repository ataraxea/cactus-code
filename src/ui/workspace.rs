use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, Length};

use super::theme;
use crate::app::Message;

fn shortcut(label: &'static str, keys: &'static str) -> Element<'static, Message> {
    row![
        container(text(label).size(12).color(theme::TEXT)).width(180),
        text(keys).size(12).color(theme::MUTED),
    ]
    .spacing(24)
    .into()
}

pub fn view() -> Element<'static, Message> {
    let welcome = column![
        text("cactus.").size(28).color(theme::ACCENT),
        column![
            shortcut("New file", "Ctrl+N"),
            shortcut("Open file", "Ctrl+O"),
            shortcut("Open folder", "Ctrl+Shift+O"),
        ]
        .spacing(12),
    ]
    .spacing(32)
    .align_x(Alignment::Center);

    container(welcome)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}
