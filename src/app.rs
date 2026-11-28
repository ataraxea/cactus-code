use std::collections::HashMap;
use std::path::PathBuf;

use iced::widget::{column, container, row};
use iced::{Element, Length, Task, window};

use crate::core::filesystem::{self, FileEntry};
use crate::ui::{sidebar, statusbar, theme, titlebar, workspace};

#[derive(Default)]
pub struct Cactus {
    pub root: Option<PathBuf>,
    pub directories: HashMap<PathBuf, Vec<FileEntry>>,
    pub active_file: Option<PathBuf>,
    pub file_content: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    DragWindow,
    MinimizeWindow,
    MaximizeWindow,
    CloseWindow,

    OpenFolder,
    FolderSelected(Option<PathBuf>),
    ToggleFolder(PathBuf),
    OpenFile(PathBuf),
    PickFile,
    FileSelected(Option<PathBuf>),
}

impl Cactus {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenFolder => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .pick_folder()
                        .await
                        .map(|folder| folder.path().to_path_buf())
                },
                Message::FolderSelected,
            ),

            Message::FolderSelected(Some(path)) => {
                match filesystem::read_directory(&path) {
                    Ok(entries) => {
                        self.directories.clear();
                        self.directories.insert(path.clone(), entries);
                        self.root = Some(path);
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(error.to_string());
                    }
                }

                Task::none()
            }

            Message::ToggleFolder(path) => {
                if self.directories.contains_key(&path) {
                    self.directories.remove(&path);
                } else {
                    match filesystem::read_directory(&path) {
                        Ok(entries) => {
                            self.directories.insert(path, entries);
                            self.error = None;
                        }
                        Err(error) => {
                            self.error = Some(error.to_string());
                        }
                    }
                }

                Task::none()
            }

            Message::PickFile => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .pick_file()
                        .await
                        .map(|file| file.path().to_path_buf())
                },
                Message::FileSelected,
            ),

            Message::OpenFile(path) | Message::FileSelected(Some(path)) => {
                match std::fs::read_to_string(&path) {
                    Ok(content) => {
                        self.active_file = Some(path);
                        self.file_content = content;
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(error.to_string());
                    }
                }

                Task::none()
            }

            Message::FolderSelected(None) | Message::FileSelected(None) => Task::none(),

            message => window::latest().then(move |id| {
                let Some(id) = id else {
                    return Task::none();
                };

                match message {
                    Message::DragWindow => window::drag(id),
                    Message::MinimizeWindow => window::minimize(id, true),
                    Message::MaximizeWindow => window::toggle_maximize(id),
                    Message::CloseWindow => window::close(id),
                    _ => Task::none(),
                }
            }),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content = column![
            titlebar::view(),
            row![sidebar::view(self), workspace::view(self),].height(Length::Fill),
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
