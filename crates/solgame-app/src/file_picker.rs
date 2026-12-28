//! One picker per dialog. Desktop dialogs browse folders in the game.
//! A browser asks the host and receives the chosen bytes on a later frame.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod native;
use std::path::PathBuf;

pub enum Selection {
    Local {
        path: PathBuf,
        bytes: Option<Vec<u8>>,
    },
    Bytes(Vec<u8>),
    TooLarge,
    Unreadable,
}

pub enum Folder {
    Pictures,
    Downloads,
}

pub trait FilePicker {
    /// An external chooser replaces the list of local files.
    fn external(&self) -> bool;
    fn start_folder(&self, folder: Folder) -> Option<PathBuf>;
    fn request(&mut self, extensions: &[&str]);
    /// Matching downloads, newest first. Browsers cannot enumerate them.
    fn downloads(&self, extension: &str) -> Vec<PathBuf>;
    /// The caller supplies an application-generated name. A browser download
    /// does not expose a path or confirm that the player kept it.
    fn export(
        &mut self,
        stem: &str,
        extension: &str,
        bytes: &[u8],
    ) -> std::io::Result<Option<PathBuf>>;
    /// Take one selection. Cancelling leaves the current preview alone.
    fn poll(&mut self) -> Option<Selection>;
}

pub fn system() -> Box<dyn FilePicker> {
    Box::<crate::services::SystemPicker>::default()
}

fn dropped() -> Option<Selection> {
    let file = crate::toolkit::dropped_file()?;
    Some(match (file.path, file.bytes) {
        (_, Some(bytes)) if bytes.len() > solgame_app::backup::MAX_BYTES => Selection::TooLarge,
        (Some(path), bytes) => Selection::Local { path, bytes },
        (None, Some(bytes)) => Selection::Bytes(bytes),
        _ => Selection::Unreadable,
    })
}

#[cfg(any(test, target_arch = "wasm32"))]
fn accept(extensions: &[&str]) -> String {
    extensions
        .iter()
        .map(|ext| format!(".{ext}"))
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(target_arch = "wasm32")]
#[derive(Default)]
pub(crate) struct BrowserPicker {
    waiting: bool,
}

#[cfg(target_arch = "wasm32")]
impl FilePicker for BrowserPicker {
    fn external(&self) -> bool {
        true
    }
    fn start_folder(&self, _: Folder) -> Option<PathBuf> {
        None
    }
    fn downloads(&self, _: &str) -> Vec<PathBuf> {
        Vec::new()
    }
    fn export(
        &mut self,
        stem: &str,
        extension: &str,
        bytes: &[u8],
    ) -> std::io::Result<Option<PathBuf>> {
        solgame_app::platform::download(&format!("{stem}.{extension}"), bytes);
        Ok(None)
    }
    fn request(&mut self, extensions: &[&str]) {
        self.waiting = true;
        solgame_app::platform::pick(&accept(extensions));
    }
    fn poll(&mut self) -> Option<Selection> {
        use solgame_app::platform::{picked, Picked};
        if let Some(file) = dropped() {
            self.waiting = false;
            return Some(file);
        }
        if !self.waiting {
            return None;
        }
        let result = picked()?;
        self.waiting = false;
        match result {
            Picked::Cancelled => None,
            Picked::Unreadable => Some(Selection::Unreadable),
            Picked::TooLarge => Some(Selection::TooLarge),
            Picked::File(bytes) => Some(Selection::Bytes(bytes)),
        }
    }
}

/// Save under a name that is not taken, and say where.
#[cfg(test)]
#[derive(Default)]
pub struct MemoryPicker {
    pub filter: String,
    pub saved: Option<(String, Vec<u8>)>,
    pub next: Option<Selection>,
}

#[cfg(test)]
impl FilePicker for MemoryPicker {
    fn external(&self) -> bool {
        true
    }
    fn start_folder(&self, _: Folder) -> Option<PathBuf> {
        None
    }
    fn downloads(&self, _: &str) -> Vec<PathBuf> {
        Vec::new()
    }
    fn export(
        &mut self,
        stem: &str,
        extension: &str,
        bytes: &[u8],
    ) -> std::io::Result<Option<PathBuf>> {
        self.saved = Some((format!("{stem}.{extension}"), bytes.into()));
        Ok(None)
    }
    fn request(&mut self, extensions: &[&str]) {
        self.filter = accept(extensions);
    }
    fn poll(&mut self) -> Option<Selection> {
        self.next.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_choice_is_delivered_once_to_the_requesting_dialog() {
        let mut picker = MemoryPicker::default();
        picker.request(&["png", "jpg"]);
        assert_eq!(picker.filter, ".png,.jpg");
        picker.export("backup", "solgame", &[1, 2]).unwrap();
        assert_eq!(picker.saved, Some(("backup.solgame".into(), vec![1, 2])));
        assert!(picker.poll().is_none());
        picker.next = Some(Selection::Bytes(vec![42]));
        assert!(MemoryPicker::default().poll().is_none());
        assert!(matches!(picker.poll(), Some(Selection::Bytes(bytes)) if bytes == [42]));
        assert!(picker.poll().is_none());
    }
}
