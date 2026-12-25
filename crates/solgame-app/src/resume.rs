//! Saved deals on disk. A file holds one [`SaveGame`]: the deal and its
//! ordered actions, replayed through the shared rules to restore the board.

use solgame_core::engine::save::SaveGame;
use std::{io, path::PathBuf};

mod store_fs;

/// How files from before the generic format start. They can no longer be
/// read, and are moved aside rather than overwritten.
const OLD_FORMAT: &[u8] = b"SOLGAME-RESUME-";

/// The error [`Store::load`] gives for such a file.
pub const TOO_OLD: &str = "Saved by a version of Solgame that is too old";

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub struct Store(PathBuf);

impl Store {
    /// The saved deal the file holds, if there is a file.
    pub fn load(&self) -> io::Result<Option<SaveGame>> {
        let Some(bytes) = self.read()? else {
            return Ok(None);
        };
        if bytes.starts_with(OLD_FORMAT) {
            return Err(invalid(TOO_OLD));
        }
        SaveGame::decode(&bytes)
            .map(Some)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    /// Whether the file is in the old format, which only moving aside can help.
    pub fn is_outdated(&self) -> io::Result<bool> {
        Ok(self
            .read()?
            .is_some_and(|bytes| bytes.starts_with(OLD_FORMAT)))
    }

    /// Cooperating writers serialize with an exclusive sibling lock. A stale
    /// lock (e.g. after a crash) intentionally fails closed instead of risking
    /// another process's checkpoint. Caller must surface I/O errors.
    pub fn save_generic(&self, save: &SaveGame) -> io::Result<()> {
        let bytes = save
            .encode()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        // Refuse anything the registry cannot replay.
        save.replay()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        use std::fmt::Write as _;
        let mut label = String::with_capacity(save.attempt.len() * 2);
        for b in &save.attempt {
            write!(&mut label, "{b:02x}").expect("writing to a String cannot fail");
        }
        self.write_atomic(&bytes, &label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::{registry, Game as _};
    use std::fs;

    fn played(id: &str, seed: u64) -> SaveGame {
        let mut game = registry::lookup_str(id).unwrap().start(seed).unwrap();
        let mut actions = Vec::new();
        for _ in 0..5 {
            let Some(&action) = game.legal_actions().first() else {
                break;
            };
            game.apply(action).unwrap();
            actions.push(action);
        }
        SaveGame {
            deal: game.deal_id(),
            attempt: crate::history::AttemptId::new().to_bytes(),
            elapsed_ms: 777,
            standard_score: false,
            actions,
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("solgame-resume-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("checkpoint")
    }

    #[test]
    fn saves_round_trip_and_unreadable_files_are_preserved() -> io::Result<()> {
        let path = scratch("generic");
        let store = Store::new(path.clone());
        assert!(store.load()?.is_none());
        let save = played("yukon", 4);
        store.save_generic(&save)?;
        assert_eq!(store.load()?, Some(save.clone()));
        // A different game replaces it.
        let other = played("freecell", 3);
        store.save_generic(&other)?;
        assert_eq!(store.load()?, Some(other));
        // A locked slot is left alone.
        let lock = path.with_extension("lock");
        fs::write(&lock, [])?;
        assert_eq!(
            store.save_generic(&save).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        fs::remove_file(lock)?;
        // An unreadable prior file is never overwritten.
        fs::write(&path, b"garbage")?;
        assert!(store.save_generic(&save).is_err());
        assert_eq!(fs::read(&path)?, b"garbage");
        // Corrupt content is refused rather than guessed.
        let mut bytes = save.encode().unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(&path, bytes)?;
        assert!(store.load().is_err());
        assert_eq!(fs::read_dir(path.parent().unwrap())?.count(), 1);
        fs::remove_dir_all(path.parent().unwrap())
    }

    #[test]
    fn a_file_in_the_old_format_is_moved_aside_by_the_next_save() -> io::Result<()> {
        let path = scratch("old");
        let dir = path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&dir)?;
        let old = b"SOLGAME-RESUME-2\nanything";
        fs::write(&path, old)?;
        let store = Store::new(path.clone());
        assert!(store.load().is_err());
        let save = played("klondike-draw1", 7);
        store.save_generic(&save)?;
        assert_eq!(store.load()?, Some(save.clone()));
        assert_eq!(fs::read(dir.join("checkpoint.old"))?, old);
        // A second old file does not replace the one kept before.
        fs::write(&path, b"SOLGAME-RESUME-2\nlater")?;
        store.save_generic(&save)?;
        assert_eq!(fs::read(dir.join("checkpoint.old"))?, old);
        fs::remove_dir_all(dir)
    }
}
