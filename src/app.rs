use std::collections::HashMap;
use std::path::PathBuf;

use iced::keyboard::{self, Key};
use iced::widget::{column, container, row, text_editor};
use iced::{Element, Length, Subscription, Task, window};

use crate::core::document::Document;
use crate::core::filesystem::{self, FileEntry};
use crate::ui::{sidebar, statusbar, theme, titlebar, workspace};

#[derive(Default)]
pub struct Cactus {
    pub root: Option<PathBuf>,
    pub directories: HashMap<PathBuf, Vec<FileEntry>>,
    pub documents: Vec<Document>,
    pub file_menu_open: bool,
    pub active_document: Option<usize>,
    pub error: Option<String>,
    pub explorer: crate::ui::explorer::Explorer,
}

#[derive(Debug, Clone)]
pub enum Message {
    DragWindow,
    ToggleFileMenu,
    ResizeWindow(window::Direction),
    DismissFileMenu,
    ExplorerResizeStart,
    ExplorerResize(f32),
    ExplorerResizeEnd,
    ExplorerWindowResized(f32),
    MinimizeWindow,
    MaximizeWindow,
    CloseWindow,

    OpenFolder,
    FolderSelected(Option<PathBuf>),
    ToggleFolder(PathBuf),

    OpenFile(PathBuf),
    PickFile,
    FileSelected(Option<PathBuf>),

    Edit(text_editor::Action),
    SelectTab(usize),
    CloseTab(usize),
    SaveFile,
    DismissError,
}

impl Cactus {
    pub fn active(&self) -> Option<&Document> {
        self.active_document
            .and_then(|index| self.documents.get(index))
    }

    pub fn active_mut(&mut self) -> Option<&mut Document> {
        self.active_document
            .and_then(|index| self.documents.get_mut(index))
    }

    fn open_document(&mut self, path: PathBuf) {
        let path = path.canonicalize().unwrap_or(path);

        if let Some(index) = self
            .documents
            .iter()
            .position(|document| document.path == path)
        {
            self.active_document = Some(index);
            self.error = None;
            return;
        }

        match Document::open(path) {
            Ok(document) => {
                self.documents.push(document);
                self.active_document = Some(self.documents.len() - 1);
                self.error = None;
            }

            Err(error) => {
                self.error = Some(error.to_string());
            }
        }
    }

    fn close_document(&mut self, index: usize) {
        let Some(document) = self.documents.get(index) else {
            return;
        };

        if document.dirty {
            self.error = Some("Save the document before closing it.".into());
            return;
        }

        self.documents.remove(index);

        self.active_document = match self.active_document {
            _ if self.documents.is_empty() => None,

            Some(active) if active > index => Some(active - 1),

            Some(active) if active == index => Some(index.min(self.documents.len() - 1)),

            active => active,
        };
    }

    fn save_document(&mut self) {
        let Some(document) = self.active_mut() else {
            return;
        };

        if !document.dirty {
            return;
        }

        match std::fs::write(&document.path, document.content.text()) {
            Ok(()) => {
                document.dirty = false;
                self.error = None;
            }

            Err(error) => {
                self.error = Some(error.to_string());
            }
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        iced::event::listen_with(|event, _, _| {
            if let iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event
            {
                if modifiers.control() && !modifiers.alt() && !modifiers.logo() {
                    if let Key::Character(character) = key {
                        match character.to_lowercase().as_str() {
                            "s" if !modifiers.shift() => {
                                return Some(Message::SaveFile);
                            }
                            "o" if modifiers.shift() => {
                                return Some(Message::OpenFolder);
                            }
                            "o" => {
                                return Some(Message::PickFile);
                            }
                            _ => {}
                        }
                    }
                }
            }

            None
        })
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        if !matches!(&message, Message::ToggleFileMenu) {
            self.file_menu_open = false;
        }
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

            Message::ExplorerResizeStart => {
                self.explorer.dragging = true;
                Task::none()
            }

            Message::ExplorerResize(x) => {
                self.explorer.resize(x);
                Task::none()
            }

            Message::ExplorerResizeEnd => {
                self.explorer.dragging = false;
                Task::none()
            }

            Message::ExplorerWindowResized(width) => {
                self.explorer.window_resized(width);
                Task::none()
            }

            Message::ToggleFileMenu => {
                self.file_menu_open = !self.file_menu_open;
                Task::none()
            }

            Message::DismissFileMenu => {
                self.file_menu_open = false;
                Task::none()
            }

            Message::FolderSelected(Some(path)) => {
                let path = path.canonicalize().unwrap_or(path);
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
                    self.directories.retain(|key, _| !key.starts_with(&path));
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
                self.open_document(path);
                Task::none()
            }

            Message::Edit(action) => {
                if let Some(document) = self.active_mut() {
                    document.edit(action);
                }

                Task::none()
            }

            Message::SelectTab(index) => {
                if index < self.documents.len() {
                    self.active_document = Some(index);
                }

                Task::none()
            }

            Message::CloseTab(index) => {
                self.close_document(index);
                Task::none()
            }

            Message::SaveFile => {
                self.save_document();
                Task::none()
            }

            Message::DismissError => {
                self.error = None;
                Task::none()
            }

            Message::CloseWindow if self.documents.iter().any(|doc| doc.dirty) => {
                self.error = Some("Save all modified documents before exiting.".into());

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

                    Message::ResizeWindow(direction) => window::latest().then(move |id| match id {
                        Some(id) => window::drag_resize(id, direction),
                        None => Task::none(),
                    }),

                    _ => Task::none(),
                }
            }),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content = container(
            column![
                titlebar::view(self.file_menu_open),
                row![
                    sidebar::view(self),
                    sidebar::divider(self.explorer.dragging),
                    workspace::view(self),
                ]
                .height(Length::Fill)
                .width(Length::Fill),
                statusbar::view(self),
            ]
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(theme::BACKGROUND.into()),
            text_color: Some(theme::TEXT),
            ..Default::default()
        });

        let interface: Element<'_, Message> = if self.file_menu_open {
            iced::widget::stack![
                content,
                iced::widget::mouse_area(
                    iced::widget::Space::new()
                        .width(Length::Fill)
                        .height(Length::Fill)
                )
                .on_press(Message::DismissFileMenu),
                container(titlebar::menu()).padding(iced::Padding {
                    top: theme::TITLEBAR_HEIGHT,
                    left: 40.0,
                    right: 0.0,
                    bottom: 0.0,
                }),
            ]
            .into()
        } else {
            content.into()
        };

        crate::ui::frame::view(interface)
    }
}
