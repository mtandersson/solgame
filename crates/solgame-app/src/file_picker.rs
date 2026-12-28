//! One picker per dialog. Desktop dialogs browse folders in the game.
//! A browser asks the host and receives the chosen bytes on a later frame.
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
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
    #[cfg(target_arch = "wasm32")]
    {
        Box::new(BrowserPicker::default())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Box::new(NativePicker)
    }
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

#[cfg(not(target_arch = "wasm32"))]
struct NativePicker;

#[cfg(not(target_arch = "wasm32"))]
impl FilePicker for NativePicker {
    fn external(&self) -> bool {
        false
    }
    fn start_folder(&self, folder: Folder) -> Option<PathBuf> {
        match folder {
            Folder::Pictures => user_folder("PICTURES", "Pictures"),
            Folder::Downloads => user_folder("DOWNLOAD", "Downloads"),
        }
    }
    fn downloads(&self, extension: &str) -> Vec<PathBuf> {
        self.start_folder(Folder::Downloads)
            .map(|dir| matching_files(&dir, extension))
            .unwrap_or_default()
    }
    fn export(
        &mut self,
        stem: &str,
        extension: &str,
        bytes: &[u8],
    ) -> std::io::Result<Option<PathBuf>> {
        let dir = self
            .start_folder(Folder::Downloads)
            .ok_or_else(|| std::io::Error::other("No home folder"))?;
        save_file(&dir, stem, extension, bytes).map(Some)
    }
    fn request(&mut self, _: &[&str]) {}
    fn poll(&mut self) -> Option<Selection> {
        dropped()
    }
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
struct BrowserPicker {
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
#[cfg(not(target_arch = "wasm32"))]
fn save_file(dir: &Path, stem: &str, extension: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind, Write as _};
    for n in 1..1000 {
        let suffix = if n == 1 {
            String::new()
        } else {
            format!("-{n}")
        };
        let path = dir.join(format!("{stem}{suffix}.{extension}"));
        let mut file = match std::fs::File::create_new(&path) {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            file => file?,
        };
        let written = file.write_all(bytes).and_then(|()| file.sync_all());
        if let Err(error) = written {
            drop(file);
            let _ = std::fs::remove_file(&path);
            return Err(error);
        }
        return Ok(path);
    }
    Err(Error::other("Too many files with the same name"))
}

/// Files in `dir`, newest first.
#[cfg(not(target_arch = "wasm32"))]
fn matching_files(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|e| e == extension))
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            meta.is_file().then_some((
                meta.modified().unwrap_or(std::time::UNIX_EPOCH),
                entry.path(),
            ))
        })
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    files.into_iter().map(|(_, path)| path).collect()
}

/// One of the player's own folders, or their home folder without it. `key` names
/// it in `user-dirs.dirs`, `usual` everywhere else.
#[cfg(not(target_arch = "wasm32"))]
fn user_folder(key: &str, usual: &str) -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .filter(|home| home.is_absolute())?;
    let named = (cfg!(target_os = "linux"))
        .then(|| {
            let config = solgame_app::files::config_dir()?.with_file_name("user-dirs.dirs");
            folder_setting(&std::fs::read_to_string(config).ok()?, key, &home)
        })
        .flatten();
    named
        .into_iter()
        .chain([home.join(usual)])
        .find(|dir| dir.is_dir())
        .or(Some(home))
}

/// The folder in `user-dirs.dirs`, where desktops name it in the player's language.
#[cfg(not(target_arch = "wasm32"))]
fn folder_setting(text: &str, key: &str, home: &Path) -> Option<PathBuf> {
    let value = text
        .lines()
        .find_map(|line| line.trim().strip_prefix(&format!("XDG_{key}_DIR=")))?
        .trim_matches('"');
    match value.strip_prefix("$HOME") {
        Some(rest) => Some(home.join(rest.trim_start_matches('/'))),
        None => Some(PathBuf::from(value)).filter(|path| path.is_absolute()),
    }
}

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
    #[test]
    fn backups_get_a_free_name_and_are_listed_newest_first() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-downloads-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let first = save_file(&dir, "solgame-2026-12-23", "solgame", b"one")?;
        let second = save_file(&dir, "solgame-2026-12-23", "solgame", b"two")?;
        assert!(second.ends_with("solgame-2026-12-23-2.solgame"));
        std::fs::write(dir.join("other.txt"), "x")?;
        std::fs::File::options()
            .write(true)
            .open(&first)?
            .set_modified(std::time::UNIX_EPOCH)?;
        let found = matching_files(&dir, "solgame");
        assert_eq!(found, [second, first]);
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn the_downloads_folder_may_have_another_name() {
        let home = Path::new("/home/x");
        let text = "# c\nXDG_DOWNLOAD_DIR=\"$HOME/Hämtningar\"\n";
        assert_eq!(
            folder_setting(text, "DOWNLOAD", home),
            Some(home.join("Hämtningar"))
        );
        let absolute = "XDG_DOWNLOAD_DIR=\"/data/dl\"";
        assert_eq!(
            folder_setting(absolute, "DOWNLOAD", home),
            Some("/data/dl".into())
        );
        assert_eq!(folder_setting("", "DOWNLOAD", home), None);
    }
}
