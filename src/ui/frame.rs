use iced::widget::{Space, column, container, mouse_area, row};

use iced::{Element, Length, mouse, window};

use super::theme;
use crate::app::Message;

const EDGE: f32 = 5.0;

fn resize_area(
    direction: window::Direction,
    width: Length,
    height: Length,
) -> Element<'static, Message> {
    use mouse::Interaction;
    use window::Direction;

    let cursor = match direction {
        Direction::North | Direction::South => Interaction::ResizingVertically,

        Direction::East | Direction::West => Interaction::ResizingHorizontally,

        Direction::NorthWest | Direction::SouthEast => Interaction::ResizingDiagonallyDown,

        Direction::NorthEast | Direction::SouthWest => Interaction::ResizingDiagonallyUp,
    };

    mouse_area(Space::new().width(width).height(height))
        .interaction(cursor)
        .on_press(Message::ResizeWindow(direction))
        .into()
}

pub fn view<'a>(content: Element<'a, Message>) -> Element<'a, Message> {
    use window::Direction::*;

    let top = row![
        resize_area(NorthWest, EDGE.into(), EDGE.into()),
        resize_area(North, Length::Fill, EDGE.into()),
        resize_area(NorthEast, EDGE.into(), EDGE.into()),
    ];

    let middle = row![
        resize_area(West, EDGE.into(), Length::Fill),
        container(content).width(Length::Fill).height(Length::Fill),
        resize_area(East, EDGE.into(), Length::Fill),
    ]
    .height(Length::Fill);

    let bottom = row![
        resize_area(SouthWest, EDGE.into(), EDGE.into()),
        resize_area(South, Length::Fill, EDGE.into()),
        resize_area(SouthEast, EDGE.into(), EDGE.into()),
    ];

    container(
        column![top, middle, bottom]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .style(|_| container::Style {
        background: Some(theme::TITLEBAR.into()),
        ..Default::default()
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
