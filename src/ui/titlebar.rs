use iced::{Alignment, Border, Element, Length};

use iced::widget::{Space, button, column, container, mouse_area, row, text};

use super::{chrome, theme};
use crate::app::Message;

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

fn window_button(glyph: chrome::Glyph, message: Message, close: bool) -> Element<'static, Message> {
    button(
        container(chrome::glyph(glyph, 12))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(44)
    .height(theme::TITLEBAR_HEIGHT)
    .padding(0)
    .on_press(message)
    .style(move |_, status| button::Style {
        background: match status {
            button::Status::Hovered | button::Status::Pressed => {
                Some(if close { theme::DANGER } else { theme::HOVER }.into())
            }
            _ => None,
        },
        border: Border::default(),
        text_color: theme::TEXT,
        ..Default::default()
    })
    .into()
}

fn menu_item(
    label: &'static str,
    shortcut: &'static str,
    message: Message,
) -> Element<'static, Message> {
    button(
        row![
            text(label).size(12).color(theme::TEXT),
            Space::new().width(Length::Fill),
            text(shortcut).size(11).color(theme::MUTED),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
    )
    .padding([7, 12])
    .width(Length::Fill)
    .on_press(message)
    .style(flat)
    .into()
}

pub fn menu() -> Element<'static, Message> {
    container(column![
        menu_item("Open File...", "Ctrl+O", Message::PickFile,),
        menu_item("Open Folder...", "Ctrl+Shift+O", Message::OpenFolder,),
        menu_item("Save", "Ctrl+S", Message::SaveFile,),
        menu_item("Exit", "Alt+F4", Message::CloseWindow,),
    ])
    .padding(4)
    .width(280)
    .style(|_| container::Style {
        background: Some(theme::TITLEBAR.into()),
        border: Border {
            color: theme::BORDER,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    })
    .into()
}

pub fn view(open: bool) -> Element<'static, Message> {
    let branding = container(text("cactus.").size(14).color(theme::ACCENT))
        .padding([0, 12])
        .center_y(Length::Fill);

    let file = button(container(text("File").size(12)).center_y(Length::Fill))
        .padding([0, 12])
        .height(theme::TITLEBAR_HEIGHT)
        .on_press(Message::ToggleFileMenu)
        .style(move |current_theme, status| {
            let mut style = flat(current_theme, status);

            if open {
                style.background = Some(theme::HOVER.into());
            }

            style
        });

    let drag_area = mouse_area(
        container(text("Cactus Code").size(12).color(theme::MUTED))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .on_press(Message::DragWindow);

    let controls = row![
        window_button(chrome::Glyph::Minimize, Message::MinimizeWindow, false,),
        window_button(chrome::Glyph::Maximize, Message::MaximizeWindow, false,),
        window_button(chrome::Glyph::Close, Message::CloseWindow, true,),
    ];

    container(
        row![branding, file, drag_area, controls]
            .align_y(Alignment::Center)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(theme::TITLEBAR_HEIGHT)
    .style(|_| container::Style {
        background: Some(theme::TITLEBAR.into()),
        ..Default::default()
    })
    .into()
}
