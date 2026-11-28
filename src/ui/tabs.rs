use iced::widget::{Row, Space, button, column, container, row, scrollable, text};

use iced::{Alignment, Border, Color, Element, Length};

use super::{chrome, icons, theme};
use crate::app::{Cactus, Message};

const TAB_HEIGHT: f32 = 34.0;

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
    let mut tabs = Row::new().align_y(Alignment::Center);

    for (index, document) in app.documents.iter().enumerate() {
        let active = app.active_document == Some(index);

        let filename = text(document.name())
            .size(12)
            .color(if active { theme::TEXT } else { theme::MUTED })
            .wrapping(iced::widget::text::Wrapping::None);

        let label = button(
            container(
                row![icons::file(&document.path), filename,]
                    .spacing(8)
                    .align_y(Alignment::Center),
            )
            .center_y(TAB_HEIGHT),
        )
        .padding([0, 12])
        .height(TAB_HEIGHT)
        .on_press(Message::SelectTab(index))
        .style(flat);

        let close_content: Element<'_, Message> = if document.dirty {
            text("•").size(14).color(theme::ACCENT).into()
        } else {
            chrome::glyph(chrome::Glyph::Close, 12).into()
        };

        let close = button(container(close_content).center_x(26).center_y(TAB_HEIGHT))
            .padding(0)
            .width(26)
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

        let tab = container(column![
            row![label, close]
                .height(TAB_HEIGHT)
                .align_y(Alignment::Center),
            underline,
        ])
        .width(Length::Shrink)
        .height(TAB_HEIGHT + 1.0)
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
            .height(TAB_HEIGHT + 1.0)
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
            .width(Length::Fill)
            .height(TAB_HEIGHT + 1.0),
    )
    .padding(iced::Padding {
        top: 4.0,
        left: 0.0,
        right: 0.0,
        bottom: 0.0,
    })
    .width(Length::Fill)
    .height(TAB_HEIGHT + 5.0)
    .style(|_| container::Style {
        background: Some(theme::SIDEBAR.into()),
        ..Default::default()
    })
    .into()
}
