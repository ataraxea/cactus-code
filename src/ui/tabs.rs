use iced::widget::{Row, button, column, container, row, scrollable, text};
use iced::{Alignment, Border, Color, Element, Length};

use super::{icons, theme};
use crate::app::{Cactus, Message};

pub fn view(app: &Cactus) -> Element<'_, Message> {
    let mut tabs = Row::new();

    for (index, document) in app.documents.iter().enumerate() {
        let active = app.active_document == Some(index);

        let label = button(
            row![
                icons::file(&document.path),
                text(document.name()).size(12).color(if active {
                    theme::TEXT
                } else {
                    theme::MUTED
                }),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([0, 12])
        .height(30)
        .on_press(Message::SelectTab(index))
        .style(|_, status| button::Style {
            background: match status {
                button::Status::Hovered | button::Status::Pressed => Some(theme::HOVER.into()),
                _ => None,
            },
            text_color: theme::TEXT,
            border: Border::default(),
            ..Default::default()
        });

        let close = button(text(if document.dirty { "•" } else { "×" }).size(14).color(
            if document.dirty {
                theme::ACCENT
            } else {
                theme::MUTED
            },
        ))
        .width(28)
        .height(30)
        .padding(0)
        .on_press(Message::CloseTab(index))
        .style(|_, status| button::Style {
            background: match status {
                button::Status::Hovered | button::Status::Pressed => Some(theme::HOVER.into()),
                _ => None,
            },
            text_color: theme::TEXT,
            border: Border::default(),
            ..Default::default()
        });

        let indicator = container(text(""))
            .height(2)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(
                    if active {
                        theme::ACCENT
                    } else {
                        Color::TRANSPARENT
                    }
                    .into(),
                ),
                ..Default::default()
            });

        let tab = container(column![
            indicator,
            row![label, close].align_y(Alignment::Center),
        ])
        .style(move |_| container::Style {
            background: Some(
                if active {
                    theme::BACKGROUND
                } else {
                    theme::SIDEBAR
                }
                .into(),
            ),
            ..Default::default()
        });

        tabs = tabs.push(tab);
    }

    container(
        scrollable(tabs)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::default(),
            ))
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(34)
    .style(|_| container::Style {
        background: Some(theme::SIDEBAR.into()),
        ..Default::default()
    })
    .into()
}
