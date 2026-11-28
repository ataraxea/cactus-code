use iced::widget::text_editor;
use std::io;
use std::path::PathBuf;

pub struct Document {
    pub path: PathBuf,
    pub content: text_editor::Content,
    pub dirty: bool,
}

impl Document {
    pub fn open(path: PathBuf) -> io::Result<Self> {
        let metadata = std::fs::metadata(&path)?;

        // Temporary limit for the first editor version.
        if metadata.len() > 8 * 1024 * 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "File exceeds the 8 MiB editor limit",
            ));
        }

        let source = std::fs::read_to_string(&path)?;

        Ok(Self {
            path,
            content: text_editor::Content::with_text(&source),
            dirty: false,
        })
    }

    pub fn name(&self) -> String {
        self.path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    pub fn edit(&mut self, action: text_editor::Action) {
        if matches!(&action, text_editor::Action::Edit(_)) {
            self.dirty = true;
        }

        self.content.perform(action);
    }
}
