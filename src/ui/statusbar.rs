use iced::widget::{Space, container, row, text};
use iced::{Alignment, Element, Length};

use super::theme;
use crate::app::Message;

pub fn view() -> Element<'static, Message> {
    container(
        row![
            text("Ready").size(11).color(theme::ACCENT),
            Space::new().width(Length::Fill),
            text("UTF-8").size(11).color(theme::MUTED),
            text("v0.0.1").size(11).color(theme::MUTED),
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
