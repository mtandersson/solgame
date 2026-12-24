//! Saving the card spacing (#499) in `card-spacing.conf`. The choice itself
//! lives in `solgame_app::card_spacing`, where the board layouts read it.
use crate::appearance::{atomic_save, read_choice, user_config};
use solgame_app::card_spacing::{self, Spacing};
use std::{io, path::Path};

const HEADER: &str = "solgame-spacing-v1";
const FILE: &str = "card-spacing.conf";

/// Read the saved spacing at startup. A missing or unreadable file means Standard.
pub fn load() {
    if let Some(spacing) = user_config(FILE).and_then(|p| read(&p)) {
        card_spacing::set(spacing);
    }
}

/// Switch to the next spacing and remember it. A failed save only warns: the
/// choice still applies to this session.
pub fn cycle() -> Spacing {
    let spacing = card_spacing::current().next();
    card_spacing::set(spacing);
    if let Some(path) = user_config(FILE) {
        if let Err(error) = write(&path, spacing) {
            eprintln!("Could not save the card spacing: {error}");
        }
    }
    spacing
}

fn read(path: &Path) -> Option<Spacing> {
    Spacing::from_key(&read_choice(path, HEADER)?)
}

fn write(path: &Path, spacing: Spacing) -> io::Result<()> {
    atomic_save(path, format!("{HEADER}\n{}\n", spacing.key()).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_spacing_round_trips_and_garbage_means_standard() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-spacing-{}", std::process::id()));
        let path = dir.join(FILE);
        for spacing in Spacing::ALL {
            write(&path, spacing)?;
            assert_eq!(read(&path), Some(spacing));
        }
        std::fs::write(&path, "solgame-spacing-v1\ntight\n")?;
        assert_eq!(read(&path), None);
        std::fs::write(&path, "other\nroomy\n")?;
        assert_eq!(read(&path), None);
        std::fs::remove_dir_all(dir)
    }
}
