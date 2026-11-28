use iced::widget::{Space, button, column, container, row, text, text_editor};
use iced::{Alignment, Border, Element, Font, Length};

use super::{tabs, theme};
use crate::app::{Cactus, Message};

fn action(label: &'static str, message: Message) -> Element<'static, Message> {
    button(text(label).size(13).color(theme::TEXT))
        .padding([8, 16])
        .width(220)
        .on_press(message)
        .style(|_, status| button::Style {
            background: match status {
                button::Status::Hovered | button::Status::Pressed => Some(theme::HOVER.into()),
                _ => None,
            },
            text_color: theme::TEXT,
            border: Border::default(),
            ..Default::default()
        })
        .into()
}

pub fn view(app: &Cactus) -> Element<'_, Message> {
    let mut content = column![].width(Length::Fill).height(Length::Fill);

    if let Some(error) = &app.error {
        content = content.push(
            container(
                row![
                    text(error).size(12).color(theme::TEXT),
                    Space::new().width(Length::Fill),
                    button(text("×")).on_press(Message::DismissError),
                ]
                .align_y(Alignment::Center),
            )
            .padding(8)
            .width(Length::Fill)
            .style(|_| container::Style {
                background: Some(theme::DANGER.into()),
                ..Default::default()
            }),
        );
    }

    if let Some(document) = app.active() {
        let language = crate::core::language::detect(&document.path);
        let editor = text_editor(&document.content)
            .font(Font::with_name("JetBrains Mono"))
            .size(13)
            .highlight(language.syntax, iced::highlighter::Theme::Base16Ocean)
            .padding(12)
            .height(Length::Fill)
            .on_action(Message::Edit)
            .style(|current_theme, status| {
                let mut style = text_editor::default(current_theme, status);

                style.background = theme::BACKGROUND.into();
                style.border = Border::default();
                style.value = theme::TEXT;
                style.selection = theme::HOVER;

                style
            });

        content = content.push(tabs::view(app)).push(editor);

        return content.into();
    }

    let welcome = column![
        text("cactus.").size(28).color(theme::ACCENT),
        column![
            action("Open file    Ctrl+O", Message::PickFile),
            action("Open folder  Ctrl+Shift+O", Message::OpenFolder),
        ]
        .spacing(4),
    ]
    .spacing(24)
    .align_x(Alignment::Center);

    content
        .push(
            container(welcome)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        )
        .into()
}
