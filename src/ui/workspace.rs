use iced::widget::{Space, button, column, container, row, text, text_editor};

use iced::{Alignment, Border, Element, Font, Length};

use super::{tabs, theme};
use crate::app::{Cactus, Message};

fn action(
    label: &'static str,
    shortcut: &'static str,
    message: Message,
) -> Element<'static, Message> {
    let key = container(
        text(shortcut)
            .size(11)
            .color(theme::MUTED)
            .wrapping(iced::widget::text::Wrapping::None),
    )
    .padding([3, 6])
    .style(|_| container::Style {
        background: Some(theme::TITLEBAR.into()),
        border: Border {
            color: theme::BORDER,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    });

    button(
        row![
            text(label).size(13).color(theme::TEXT),
            Space::new().width(Length::Fill),
            key,
        ]
        .spacing(20)
        .align_y(Alignment::Center),
    )
    .padding([8, 12])
    .width(340)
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
            .line_height(iced::widget::text::LineHeight::Relative(1.5))
            .wrapping(iced::widget::text::Wrapping::None)
            .highlight_with::<iced::highlighter::Highlighter>(
                iced::highlighter::Settings {
                    token: language.syntax,
                    theme: iced::highlighter::Theme::Base16Ocean,
                },
                |highlight, _| {
                    let mut format = highlight.to_format();

                    // Preserve JetBrains Mono for every token.
                    format.font = None;

                    format
                },
            )
            .padding(14)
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

        return content.push(tabs::view(app)).push(editor).into();
    }

    let welcome = column![
        text("cactus.").size(30).color(theme::ACCENT),
        column![
            action("Open file", "Ctrl + O", Message::PickFile,),
            action("Open folder", "Ctrl + Shift + O", Message::OpenFolder,),
        ]
        .spacing(4),
    ]
    .spacing(30)
    .align_x(Alignment::Center);

    content
        .push(
            container(welcome)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        )
        .into()
}
