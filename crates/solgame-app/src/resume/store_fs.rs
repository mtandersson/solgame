//! Checkpoint slot paths, bounded filesystem reads, and atomic replacement.

use super::{invalid, Store, MAX_FILE};
use crate::spec_game::SpecGame;
use solgame_core::engine::save;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

struct Cleanup<'a>(&'a Path);
impl Drop for Cleanup<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0);
    }
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    pub fn for_user() -> io::Result<Self> {
        fn absolute(key: &str) -> Option<PathBuf> {
            std::env::var_os(key)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
        }
        let base = if cfg!(target_os = "windows") {
            absolute("LOCALAPPDATA")
        } else if cfg!(target_os = "macos") {
            absolute("HOME").map(|p| p.join("Library/Application Support"))
        } else {
            absolute("XDG_DATA_HOME").or_else(|| absolute("HOME").map(|p| p.join(".local/share")))
        };
        base.map(|path| Self::new(path.join("solgame/checkpoint.bin")))
            .ok_or_else(|| io::Error::other("No user data directory"))
    }

    /// The automatic-save slot of one game: `solgame/saves/<game id>.bin`.
    /// Ids come from specs, but a slot path must never escape its directory.
    pub fn for_game(game_id: &str) -> io::Result<Self> {
        let main = Self::for_user()?;
        Self::in_dir(&main.0.with_file_name("saves"), game_id)
    }

    pub fn in_dir(dir: &Path, game_id: &str) -> io::Result<Self> {
        let safe = !game_id.is_empty()
            && game_id.len() <= 64
            && game_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if !safe {
            return Err(invalid("Unsafe game id for a save slot"));
        }
        Ok(Self::new(dir.join(format!("{game_id}.bin"))))
    }

    /// Games with the player's own rules that have an unfinished deal in a slot.
    pub fn own_rules_slots() -> Vec<SpecGame> {
        Self::for_user()
            .map(|main| Self::own_rules_in(&main.0.with_file_name("saves")))
            .unwrap_or_default()
    }

    fn own_rules_in(dir: &Path) -> Vec<SpecGame> {
        let Ok(files) = fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut games: Vec<_> = files
            .flatten()
            .filter_map(|file| {
                let name = file.file_name();
                SpecGame::from_id(name.to_str()?.strip_suffix(".bin")?)
            })
            .filter(|game| game.has_own_rules())
            .collect();
        games.sort_unstable();
        games
    }

    pub fn exists(&self) -> bool {
        fs::symlink_metadata(&self.0).is_ok()
    }

    /// Delete the slot. A missing file is success.
    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_file(&self.0) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    pub(super) fn read(&self) -> io::Result<Option<Vec<u8>>> {
        let meta = match fs::symlink_metadata(&self.0) {
            Ok(meta) => meta,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        if !meta.is_file() || meta.len() > MAX_FILE.max(save::MAX_FILE) as u64 {
            return Err(invalid("Not a bounded regular resume file"));
        }
        let mut bytes = Vec::new();
        File::open(&self.0)?
            .take(MAX_FILE.max(save::MAX_FILE) as u64 + 1)
            .read_to_end(&mut bytes)?;
        Ok(Some(bytes))
    }

    pub(super) fn write_atomic(&self, bytes: &[u8], label: &str) -> io::Result<()> {
        let dir = self
            .0
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| io::Error::other("Resume path needs a parent directory"))?;
        fs::create_dir_all(dir)?;
        fn add_suffix(path: &Path, suffix: &str) -> PathBuf {
            let mut name = path.as_os_str().to_os_string();
            name.push(suffix);
            PathBuf::from(name)
        }
        let lock = add_suffix(&self.0, ".lock");
        drop(
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock)?,
        );
        let _lock = Cleanup(&lock);
        self.load_any()?; // Preserve any unreadable or unsupported prior checkpoint.
        let scratch = add_suffix(&self.0, &format!(".{label}.tmp"));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&scratch)?;
        let _scratch = Cleanup(&scratch);
        let ready = file.write_all(bytes).and_then(|_| file.sync_all());
        drop(file);
        ready?;
        fs::rename(&scratch, &self.0)?;
        #[cfg(unix)]
        File::open(dir)?.sync_all()?;
        Ok(())
    }
}

#[test]
fn slots_of_own_rules_are_found_by_file_name() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-own-slots-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    for name in [
        "freecell--ek.bin",
        "freecell.bin",
        "freecell--zz.bin",
        "x.tmp",
    ] {
        fs::write(dir.join(name), b"")?;
    }
    let found = Store::own_rules_in(&dir);
    assert_eq!(found, [SpecGame::from_id("freecell--ek").unwrap()]);
    assert!(Store::own_rules_in(&dir.join("missing")).is_empty());
    fs::remove_dir_all(dir)
}
