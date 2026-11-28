use iced::widget::{column, container, rule, text};
use iced::{Element, Length};

use super::theme;
use crate::app::Message;

pub fn view() -> Element<'static, Message> {
    let content = column![
        container(text("EXPLORER").size(11).color(theme::MUTED)).padding([10, 12]),
        rule::horizontal(1).style(|_| rule::Style {
            color: theme::BORDER,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }),
        container(
            text("No folder opened")
                .size(theme::FONT_SIZE)
                .color(theme::MUTED)
        )
        .padding(12),
    ];

    container(content)
        .width(theme::SIDEBAR_WIDTH)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(theme::SIDEBAR.into()),
            ..Default::default()
        })
        .into()
}
