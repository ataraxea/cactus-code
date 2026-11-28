use iced::widget::{button, column, container, scrollable, text};
use iced::{Alignment, Border, Element, Length};

use super::theme;
use crate::app::{Cactus, Message};

fn action(label: &'static str, message: Message) -> Element<'static, Message> {
    button(text(label).size(13).color(theme::TEXT))
        .padding([8, 16])
        .width(200)
        .style(|_, status| button::Style {
            background: match status {
                button::Status::Hovered | button::Status::Pressed => Some(theme::HOVER.into()),
                _ => None,
            },
            text_color: theme::TEXT,
            border: Border::default(),
            ..Default::default()
        })
        .on_press(message)
        .into()
}

pub fn view(app: &Cactus) -> Element<'_, Message> {
    if let Some(error) = &app.error {
        return container(text(error).size(13).color(theme::DANGER))
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
    }

    if let Some(path) = &app.active_file {
        let filename = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();

        let tab = container(text(filename).size(12).color(theme::TEXT))
            .padding([9, 16])
            .width(Length::Fill)
            .style(|_| container::Style {
                background: Some(theme::SIDEBAR.into()),
                ..Default::default()
            });

        let content = scrollable(
            container(text(&app.file_content).size(13).color(theme::TEXT))
                .padding(16)
                .width(Length::Fill),
        )
        .height(Length::Fill);

        return column![tab, content]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
    }

    let welcome = column![
        text("cactus.").size(28).color(theme::ACCENT),
        column![
            action("Open file", Message::PickFile),
            action("Open folder", Message::OpenFolder),
        ]
        .spacing(4),
    ]
    .spacing(24)
    .align_x(Alignment::Center);

    container(welcome)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}
