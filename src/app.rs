use iced::widget::{column, container, row};
use iced::{Element, Length, Task, window};

use crate::ui::{sidebar, statusbar, theme, titlebar, workspace};

#[derive(Default)]
pub struct Cactus;

#[derive(Debug, Clone)]
pub enum Message {
    DragWindow,
    MinimizeWindow,
    MaximizeWindow,
    CloseWindow,
}

impl Cactus {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        window::latest().then(move |id| {
            let Some(id) = id else {
                return Task::none();
            };

            match message {
                Message::DragWindow => window::drag(id),
                Message::MinimizeWindow => window::minimize(id, true),
                Message::MaximizeWindow => window::toggle_maximize(id),
                Message::CloseWindow => window::close(id),
            }
        })
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content = column![
            titlebar::view(),
            row![sidebar::view(), workspace::view(),].height(Length::Fill),
            statusbar::view(),
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(theme::BACKGROUND.into()),
                text_color: Some(theme::TEXT),
                ..Default::default()
            })
            .into()
    }
}
