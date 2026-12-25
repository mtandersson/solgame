//! Filesystem helpers shared by locally stored preferences.

use solgame_app::spec_game::SpecGame;
use solgame_app::{backup, files, platform};
use std::{
    io::{self, Read as _},
    path::{Path, PathBuf},
};

/// Replace the file in one step, in a folder that is made if needed.
pub(crate) fn atomic_save(path: &Path, contents: &[u8]) -> io::Result<()> {
    use std::{io::Write, time::SystemTime};

    if let Some(folder) = path.parent() {
        files::create_dir_all(folder)?;
    }
    let nonce = platform::wall_clock()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let scratch = path.with_extension(format!("{}.{}.tmp", platform::process_id(), nonce));
    let mut file = files::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&scratch)?;
    let result = file.write_all(contents).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| files::rename(&scratch, path));
    if result.is_err() {
        let _ = files::remove_file(scratch);
    }
    result
}

/// Where the settings file `name` is kept.
pub(crate) fn user_config(name: &str) -> Option<PathBuf> {
    debug_assert!(
        backup::keeps(name) || matches!(name, "last-game" | "copied.txt"),
        "backup.rs must list {name}, or it is missing from backups"
    );
    #[cfg(test)]
    let folder = test_folder::get();
    #[cfg(not(test))]
    let folder = files::config_dir();
    Some(folder?.join(name))
}

/// Tests never touch the settings of whoever runs them. One that needs a folder
/// asks for its own.
#[cfg(test)]
pub(crate) mod test_folder {
    use std::{cell::RefCell, path::PathBuf};

    thread_local! {
        static FOLDER: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    }

    pub fn get() -> Option<PathBuf> {
        FOLDER.with_borrow(Clone::clone)
    }

    /// The folder is there for this thread until this is dropped.
    pub struct TestFolder(pub PathBuf);

    impl TestFolder {
        pub fn new(name: &str) -> Self {
            let id = std::process::id();
            let path = std::env::temp_dir().join(format!("solgame-settings-{id}-{name}"));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            FOLDER.set(Some(path.clone()));
            Self(path)
        }
    }

    impl Drop for TestFolder {
        fn drop(&mut self) {
            FOLDER.set(None);
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

pub(crate) fn save_config(name: &str, text: &str) -> io::Result<()> {
    let path = user_config(name).ok_or_else(|| io::Error::other("no config directory"))?;
    atomic_save(&path, text.as_bytes())
}

/// The game keys in a list that starts with `header`. No file is an empty list.
pub(crate) fn read_game_keys(path: &Path, header: &str, limit: usize) -> io::Result<Vec<String>> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, format!("Not a {header} list"));
    let bytes = files::read_limited(path, limit as u64)?.unwrap_or_default();
    let text = String::from_utf8(bytes).map_err(|_| invalid())?;
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let mut lines = text.lines();
    if lines.next() != Some(header) {
        return Err(invalid());
    }
    let mut keys: Vec<String> = lines
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect();
    // An unfinished last line that names no game is a cut-off key, not a game
    // from another build.
    if !text.ends_with('\n') {
        keys.pop_if(|key| SpecGame::from_key(key).is_none());
    }
    Ok(keys)
}

/// A setting with one value: a header line and the key of the choice. The file
/// may be a link, as in a folder of shared settings.
pub(crate) fn read_choice(path: &Path, header: &str) -> Option<String> {
    let mut text = String::new();
    files::File::open(path)
        .ok()?
        .take(1024)
        .read_to_string(&mut text)
        .ok()?;
    let mut lines = text.lines();
    (lines.next()? == header).then_some(())?;
    lines.next().map(str::to_string)
}

#[cfg(all(test, unix))]
#[test]
fn a_choice_is_read_through_a_link() {
    let dir = std::env::temp_dir().join(format!("solgame-linked-choice-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("real"), "HEADER\nfast\n").unwrap();
    let link = dir.join("link");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(dir.join("real"), &link).unwrap();
    assert_eq!(read_choice(&link, "HEADER").as_deref(), Some("fast"));
    std::fs::remove_dir_all(dir).unwrap();
}
