use std::path::Path;
use std::time::Duration;

use iced::widget::{
    Column, Row, Space, button, column, container, mouse_area, row, rule, scrollable, text, tooltip,
};

use iced::{Alignment, Border, Color, Element, Length, mouse};

use crate::app::{Cactus, Message};

use super::{explorer, icons, theme};

const ROW_HEIGHT: f32 = 24.0;
const INDENT: f32 = 16.0;
const TEXT_SIZE: f32 = 12.0;

const GUIDE: Color = Color::from_rgb8(48, 48, 48);

const SELECTED: Color = Color::from_rgb8(40, 44, 39);

const SCROLLER: Color = Color::from_rgb8(62, 62, 62);

fn flat_style(_: &iced::Theme, status: button::Status) -> button::Style {
    button::Style {
        background: match status {
            button::Status::Hovered | button::Status::Pressed => Some(theme::HOVER.into()),
            _ => None,
        },
        text_color: theme::TEXT,
        border: Border::default(),
        ..Default::default()
    }
}

fn shorten(name: &str, available: f32) -> String {
    // JetBrains Mono: approximately 0.6 em.
    let char_width = TEXT_SIZE * 0.6;

    let max_chars = (available / char_width).floor().max(1.0) as usize;

    if name.chars().count() <= max_chars {
        return name.to_owned();
    }

    let mut result: String = name.chars().take(max_chars.saturating_sub(1)).collect();

    result.push('…');

    result
}

fn indent_guides(depth: usize) -> Element<'static, Message> {
    let mut guides = Row::new();

    for _ in 0..depth {
        let line = container(Space::new())
            .width(1)
            .height(ROW_HEIGHT)
            .style(|_| container::Style {
                background: Some(GUIDE.into()),
                ..Default::default()
            });

        guides = guides.push(container(line).center_x(INDENT).height(ROW_HEIGHT));
    }

    guides.into()
}

fn directory_tree<'a>(app: &'a Cactus, path: &Path, depth: usize) -> Column<'a, Message> {
    let mut tree = Column::new().width(Length::Fill);

    let Some(entries) = app.directories.get(path) else {
        return tree;
    };

    for entry in entries {
        let expanded = app.directories.contains_key(&entry.path);

        let active = app
            .active()
            .is_some_and(|document| document.path == entry.path);

        // Preserve enough room for the filename.
        let max_depth = ((app.explorer.width - 85.0) / INDENT).floor().max(0.0) as usize;

        let visible_depth = depth.min(max_depth);

        let available = app.explorer.width - visible_depth as f32 * INDENT - 62.0;

        let filename = shorten(&entry.name, available);

        let truncated = filename != entry.name;

        let marker = if entry.is_directory {
            if expanded { "▾" } else { "▸" }
        } else {
            " "
        };

        let icon = if entry.is_directory {
            icons::folder(expanded)
        } else {
            icons::file(&entry.path)
        };

        let message = if entry.is_directory {
            Message::ToggleFolder(entry.path.clone())
        } else {
            Message::OpenFile(entry.path.clone())
        };

        let label = text(filename)
            .size(TEXT_SIZE)
            .color(theme::TEXT)
            .wrapping(text::Wrapping::None);

        let item = button(
            row![
                indent_guides(visible_depth),
                container(text(marker).size(11).color(theme::MUTED))
                    .center_x(12)
                    .center_y(ROW_HEIGHT),
                icon,
                label,
            ]
            .spacing(4)
            .align_y(Alignment::Center)
            .height(ROW_HEIGHT),
        )
        .padding([0, 6])
        .height(ROW_HEIGHT)
        .width(Length::Fill)
        .on_press(message)
        .style(move |current_theme, status| {
            let mut style = flat_style(current_theme, status);

            if active {
                style.background = Some(SELECTED.into());
            }

            style
        });

        if truncated {
            tree = tree.push(
                tooltip(
                    item,
                    text(&entry.name).size(TEXT_SIZE).color(theme::TEXT),
                    tooltip::Position::FollowCursor,
                )
                .delay(Duration::from_millis(500))
                .padding(8)
                .style(|_| container::Style {
                    background: Some(theme::TITLEBAR.into()),

                    border: Border {
                        color: theme::BORDER,
                        width: 1.0,
                        radius: 0.0.into(),
                    },

                    ..Default::default()
                }),
            );
        } else {
            tree = tree.push(item);
        }

        if entry.is_directory && expanded {
            tree = tree.push(directory_tree(app, &entry.path, depth + 1));
        }
    }

    tree
}

pub fn divider(dragging: bool) -> Element<'static, Message> {
    let line = container(Space::new())
        .width(1)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(
                if dragging {
                    theme::ACCENT
                } else {
                    theme::BORDER
                }
                .into(),
            ),
            ..Default::default()
        });

    mouse_area(
        container(line)
            .center_x(explorer::DIVIDER_WIDTH)
            .height(Length::Fill),
    )
    .interaction(mouse::Interaction::ResizingHorizontally)
    .on_press(Message::ExplorerResizeStart)
    .into()
}

pub fn view(app: &Cactus) -> Element<'_, Message> {
    let header = container(text("EXPLORER").size(11).color(theme::MUTED))
        .padding([10, 12])
        .width(Length::Fill);

    let mut content = column![
        header,
        rule::horizontal(1).style(|_| rule::Style {
            color: theme::BORDER,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }),
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    if let Some(root) = &app.root {
        let name = root
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| root.display().to_string());

        let name = shorten(&name, app.explorer.width - 44.0);

        let root_header = container(
            row![
                icons::folder(true),
                text(name)
                    .size(12)
                    .color(theme::TEXT)
                    .wrapping(text::Wrapping::None),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([10, 12])
        .width(Length::Fill);

        content = content.push(root_header);

        let scrollbar = scrollable::Scrollbar::new()
            .width(4)
            .scroller_width(3)
            .margin(1)
            .spacing(2);

        content = content.push(
            scrollable(directory_tree(app, root, 0))
                .direction(scrollable::Direction::Vertical(scrollbar))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|current_theme, status| {
                    let mut style = scrollable::default(current_theme, status);

                    style.vertical_rail.background = None;

                    style.vertical_rail.border = Border::default();

                    style.vertical_rail.scroller.background = SCROLLER.into();

                    style.vertical_rail.scroller.border = Border::default();

                    style
                }),
        );
    } else {
        content = content
            .push(container(text("No folder opened").size(12).color(theme::MUTED)).padding(12));
    }

    container(content)
        .width(app.explorer.width)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(theme::SIDEBAR.into()),
            ..Default::default()
        })
        .into()
}
