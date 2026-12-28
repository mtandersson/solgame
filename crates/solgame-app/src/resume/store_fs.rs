//! Checkpoint slot paths, bounded filesystem reads, and atomic replacement.

use super::{invalid, Store};
use crate::files::{self as fs, OpenOptions};
use crate::spec_game::SpecGame;
use solgame_core::engine::save;
use std::{
    io::{self, Write},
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
        fs::data_dir()
            .map(|dir| Self::new(dir.join("checkpoint.bin")))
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
            .map(|main| Self::own_rules_in(fs::storage(), &main.0.with_file_name("saves")))
            .unwrap_or_default()
    }

    fn own_rules_in(storage: &dyn fs::Storage, dir: &Path) -> Vec<SpecGame> {
        let Ok(files) = storage.entries(dir, usize::MAX) else {
            return Vec::new();
        };
        Self::own_rules_from(files)
    }

    fn own_rules_from(
        files: impl Iterator<Item = io::Result<std::ffi::OsString>>,
    ) -> Vec<SpecGame> {
        let mut games: Vec<_> = files
            .flatten()
            .filter_map(|name| SpecGame::from_id(name.to_str()?.strip_suffix(".bin")?))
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
        fs::storage().remove(&self.0)
    }

    pub(super) fn read(&self) -> io::Result<Option<Vec<u8>>> {
        fs::storage().read(&self.0, save::MAX_FILE as u64)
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
        if self.is_outdated()? {
            // An earlier old file may already be there; never replace one.
            let aside = (1..100)
                .map(|n| match n {
                    1 => self.0.with_extension("old"),
                    n => self.0.with_extension(format!("old{n}")),
                })
                .find(|path| fs::symlink_metadata(path).is_err())
                .ok_or_else(|| io::Error::other("Too many old saves beside this one"))?;
            fs::rename(&self.0, aside)?;
        } else {
            self.load()?; // Preserve any unreadable prior file.
        }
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
        fs::File::open(dir)?.sync_all()?;
        Ok(())
    }
}

#[test]
fn slots_of_own_rules_are_found_by_file_name() -> io::Result<()> {
    use fs::Storage as _;
    let storage = fs::isolated_storage();
    let dir = Path::new("/data/solgame/saves");
    for name in [
        "freecell--ek.bin",
        "freecell.bin",
        "freecell--zz.bin",
        "x.tmp",
    ] {
        storage.replace(&dir.join(name), b"", None)?;
    }
    let found = Store::own_rules_in(&storage, dir);
    assert_eq!(found, [SpecGame::from_id("freecell--ek").unwrap()]);
    assert!(Store::own_rules_in(&storage, &dir.join("missing")).is_empty());
    Ok(())
}

#[test]
fn an_unreadable_entry_does_not_hide_custom_slots() {
    let names = [
        Ok("freecell--ek.bin".into()),
        Err(io::Error::other("entry unavailable")),
        Ok("freecell.bin".into()),
    ];
    assert_eq!(
        Store::own_rules_from(names.into_iter()),
        [SpecGame::from_id("freecell--ek").unwrap()]
    );
}
