use iced::widget::{Row, Space, button, column, container, row, scrollable, text};

use iced::{Alignment, Border, Color, Element, Length};

use super::{icons, theme};
use crate::app::{Cactus, Message};

const TAB_HEIGHT: f32 = 32.0;

fn flat(_: &iced::Theme, status: button::Status) -> button::Style {
    button::Style {
        background: match status {
            button::Status::Hovered | button::Status::Pressed => Some(theme::HOVER.into()),
            _ => None,
        },
        border: Border::default(),
        text_color: theme::TEXT,
        ..Default::default()
    }
}

pub fn view(app: &Cactus) -> Element<'_, Message> {
    let mut tabs = Row::new();

    for (index, document) in app.documents.iter().enumerate() {
        let active = app.active_document == Some(index);

        let select = button(
            row![
                icons::file(&document.path),
                text(document.name())
                    .size(12)
                    .color(if active { theme::TEXT } else { theme::MUTED })
                    .wrapping(iced::widget::text::Wrapping::None),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .height(TAB_HEIGHT)
        .padding([0, 10])
        .on_press(Message::SelectTab(index))
        .style(flat);

        let close_content: Element<'_, Message> = if document.dirty {
            text("•").size(14).color(theme::ACCENT).into()
        } else {
            super::chrome::glyph(super::chrome::Glyph::Close, 10).into()
        };

        let close = button(
            container(close_content)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        )
        .padding(0)
        .width(24)
        .height(TAB_HEIGHT)
        .on_press(Message::CloseTab(index))
        .style(flat);

        let underline = container(Space::new())
            .height(1)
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

        let tab = container(column![row![select, close], underline,])
            .width(Length::Shrink)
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

        let divider = container(Space::new())
            .width(1)
            .height(TAB_HEIGHT)
            .style(|_| container::Style {
                background: Some(theme::BORDER.into()),
                ..Default::default()
            });

        tabs = tabs.push(tab).push(divider);
    }

    container(
        scrollable(tabs)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::hidden(),
            ))
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(TAB_HEIGHT + 1.0)
    .style(|_| container::Style {
        background: Some(theme::SIDEBAR.into()),
        ..Default::default()
    })
    .into()
}
