use iced::{Event, Subscription, mouse, window};

use crate::app::Message;

pub const DEFAULT_WIDTH: f32 = 260.0;
pub const MIN_WIDTH: f32 = 170.0;
pub const MAX_WIDTH: f32 = 640.0;
pub const DIVIDER_WIDTH: f32 = 5.0;

pub struct Explorer {
    pub width: f32,
    pub dragging: bool,
    window_width: f32,
}

impl Default for Explorer {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            dragging: false,
            window_width: 1200.0,
        }
    }
}

impl Explorer {
    fn max_width(&self) -> f32 {
        (self.window_width * 0.55).clamp(MIN_WIDTH, MAX_WIDTH)
    }

    pub fn resize(&mut self, x: f32) {
        if self.dragging {
            self.width = (x - 5.0 - DIVIDER_WIDTH / 2.0).clamp(MIN_WIDTH, self.max_width());
        }
    }

    pub fn window_resized(&mut self, width: f32) {
        self.window_width = width;

        self.width = self.width.clamp(MIN_WIDTH, self.max_width());
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let window_events = iced::event::listen_with(|event, _, _| match event {
            Event::Window(window::Event::Resized(size))
            | Event::Window(window::Event::Opened { size, .. }) => {
                Some(Message::ExplorerWindowResized(size.width))
            }

            _ => None,
        });

        let drag_events = if self.dragging {
            iced::event::listen_with(|event, _, _| match event {
                Event::Mouse(mouse::Event::CursorMoved { position }) => {
                    Some(Message::ExplorerResize(position.x))
                }

                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Mouse(mouse::Event::CursorLeft)
                | Event::Window(window::Event::Unfocused) => Some(Message::ExplorerResizeEnd),

                _ => None,
            })
        } else {
            Subscription::none()
        };

        Subscription::batch([window_events, drag_events])
    }
}
