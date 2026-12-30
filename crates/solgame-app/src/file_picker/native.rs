use super::{dropped, FilePicker, Folder, PathBuf, Selection};
use std::path::Path;
#[derive(Default)]
pub(crate) struct NativePicker;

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
        // Flatpak forgets what is saved in the home folder it shows.
        .or_else(|| std::env::var_os("FLATPAK_ID").is_none().then_some(home))
}

/// The folder in `user-dirs.dirs`, where desktops name it in the player's language.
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

#[cfg(unix)]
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
