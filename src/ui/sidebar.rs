use std::path::Path;

use iced::widget::{Column, button, column, container, row, rule, scrollable, text};
use iced::{Border, Element, Length};

use super::theme;
use crate::app::{Cactus, Message};

fn flat_style(_: &iced::Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => Some(theme::HOVER.into()),
        _ => None,
    };

    button::Style {
        background,
        text_color: theme::TEXT,
        border: Border::default(),
        ..Default::default()
    }
}

fn directory_tree<'a>(app: &'a Cactus, path: &Path, depth: usize) -> Column<'a, Message> {
    let mut tree = Column::new();

    if let Some(entries) = app.directories.get(path) {
        for entry in entries {
            let expanded = app.directories.contains_key(&entry.path);

            let marker = if entry.is_directory {
                if expanded { "v" } else { ">" }
            } else {
                " "
            };

            let color = if entry.is_directory {
                theme::ACCENT
            } else {
                theme::TEXT
            };

            let message = if entry.is_directory {
                Message::ToggleFolder(entry.path.clone())
            } else {
                Message::OpenFile(entry.path.clone())
            };
            let active = app
                .active()
                .is_some_and(|document| document.path == entry.path);

            let item = button(
                row![
                    text(marker).size(12).color(theme::MUTED).width(14),
                    text(&entry.name).size(12).color(color),
                ]
                .spacing(4),
            )
            .padding([4, 8])
            .width(Length::Fill)
            .style(move |current_theme, status| {
                let mut style = flat_style(current_theme, status);

                if active {
                    style.background = Some(iced::Color::from_rgb8(40, 44, 39).into());
                }

                style
            })
            .on_press(message);

            tree = tree.push(
                container(item)
                    .padding(iced::Padding {
                        top: 0.0,
                        right: 0.0,
                        bottom: 0.0,
                        left: depth as f32 * 14.0,
                    })
                    .width(Length::Fill),
            );

            if entry.is_directory && expanded {
                tree = tree.push(directory_tree(app, &entry.path, depth + 1));
            }
        }
    }

    tree
}

pub fn view(app: &Cactus) -> Element<'_, Message> {
    let header = container(text("EXPLORER").size(11).color(theme::MUTED)).padding([10, 12]);

    let open_button = button(text("Open folder").size(12).color(theme::ACCENT))
        .padding([8, 12])
        .width(Length::Fill)
        .style(flat_style)
        .on_press(Message::OpenFolder);

    let mut content = column![
        header,
        rule::horizontal(1).style(|_| rule::Style {
            color: theme::BORDER,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }),
        open_button,
    ];

    if let Some(root) = &app.root {
        let name = root
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| root.display().to_string());

        content =
            content.push(container(text(name).size(12).color(theme::ACCENT)).padding([8, 12]));

        content = content.push(scrollable(directory_tree(app, root, 0)).height(Length::Fill));
    } else {
        content = content
            .push(container(text("No folder opened").size(12).color(theme::MUTED)).padding(12));
    }

    container(content)
        .width(theme::SIDEBAR_WIDTH)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(theme::SIDEBAR.into()),
            ..Default::default()
        })
        .into()
}
