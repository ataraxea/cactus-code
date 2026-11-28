use iced::widget::{Space, container, row, text};
use iced::{Alignment, Element, Length};

use super::theme;
use crate::app::{Cactus, Message};

pub fn view(app: &Cactus) -> Element<'_, Message> {
    let (status, color) = match app.active() {
        Some(document) if document.dirty => ("Modified", theme::MUTED),

        Some(_) => ("Saved", theme::ACCENT),

        None => ("Ready", theme::ACCENT),
    };

    let lines = app
        .active()
        .map(|document| format!("{} lines", document.content.line_count()))
        .unwrap_or_default();

    let name = app
        .active()
        .map(|document| document.name())
        .unwrap_or_default();

    let language = app
        .active()
        .map(|document| crate::core::language::detect(&document.path).name)
        .unwrap_or_else(|| "Plain Text".to_string());

    container(
        row![
            text(status).size(11).color(color),
            text(name).size(11).color(theme::MUTED),
            Space::new().width(Length::Fill),
            text(lines).size(11).color(theme::MUTED),
            text("UTF-8").size(11).color(theme::MUTED),
            text(language).size(11).color(theme::MUTED),
            text(env!("CARGO_PKG_VERSION")).size(11).color(theme::MUTED),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
    )
    .padding([0, 10])
    .width(Length::Fill)
    .height(theme::STATUSBAR_HEIGHT)
    .style(|_| container::Style {
        background: Some(theme::TITLEBAR.into()),
        ..Default::default()
    })
    .into()
}
