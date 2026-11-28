use iced::{
    Alignment, Border, Element, Length,
    widget::{button, container, mouse_area, row, text},
};

use super::theme;
use crate::app::Message;

fn window_button(label: &'static str, message: Message, close: bool) -> Element<'static, Message> {
    button(
        container(text(label).size(16))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(44)
    .height(theme::TITLEBAR_HEIGHT)
    .padding(0)
    .on_press(message)
    .style(move |_, status| {
        let background = match status {
            button::Status::Hovered | button::Status::Pressed => {
                Some(if close { theme::DANGER } else { theme::HOVER }.into())
            }
            _ => None,
        };

        button::Style {
            background,
            text_color: theme::TEXT,
            border: Border::default(),
            ..Default::default()
        }
    })
    .into()
}

pub fn view() -> Element<'static, Message> {
    let branding = container(text("cactus.").size(14).color(theme::ACCENT))
        .padding([0, 12])
        .center_y(Length::Fill);

    let drag_area = mouse_area(
        container(
            text("Cactus Code")
                .size(theme::FONT_SIZE)
                .color(theme::MUTED),
        )
        .center_x(Length::Fill)
        .center_y(Length::Fill),
    )
    .on_press(Message::DragWindow);

    let controls = row![
        window_button("−", Message::MinimizeWindow, false),
        window_button("□", Message::MaximizeWindow, false),
        window_button("×", Message::CloseWindow, true),
    ];

    container(
        row![branding, drag_area, controls]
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
