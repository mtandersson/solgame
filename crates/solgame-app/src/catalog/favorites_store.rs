//! On-disk format for favorite games in the catalog.

use crate::appearance::atomic_save;
use crate::variant::Variant;
use std::io::{self, Read};

const HEADER: &str = "solgame-favorites-v1";
/// Shared by the reader and the writer, and roomy enough for every game.
const MAX_BYTES: usize = 64 * 1024;

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid catalog favorites")
}

/// The favorites this build knows. Other entries are skipped, not an error.
pub(super) fn read_favorites(path: &std::path::Path, games: &[Variant]) -> io::Result<Vec<bool>> {
    let mut output = vec![false; games.len()];
    for variant in read_keys(path)?
        .iter()
        .filter_map(|key| Variant::from_favorite_key(key))
    {
        if let Some(index) = games.iter().position(|&v| v == variant) {
            output[index] = true;
        }
    }
    Ok(output)
}

/// The stored keys, including any this build does not know.
fn read_keys(path: &std::path::Path) -> io::Result<Vec<String>> {
    let metadata = match solgame_app::files::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() || metadata.len() > MAX_BYTES as u64 {
        return Err(invalid());
    }
    let mut input = String::new();
    solgame_app::files::File::open(path)?
        .take(MAX_BYTES as u64 + 1)
        .read_to_string(&mut input)?;
    if input.len() > MAX_BYTES {
        return Err(invalid());
    }
    if input.is_empty() {
        return Ok(Vec::new());
    }
    let mut lines = input.lines();
    if lines.next() != Some(HEADER) {
        return Err(invalid());
    }
    let mut keys: Vec<String> = lines
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect();
    // An unfinished last line that names no game is a cut-off key, not a game
    // from another build.
    if !input.ends_with('\n') {
        keys.pop_if(|key| Variant::from_favorite_key(key).is_none());
    }
    Ok(keys)
}

pub(super) fn save_favorites(
    path: &std::path::Path,
    games: &[Variant],
    value: &[bool],
) -> io::Result<()> {
    // Refuse a destination in another format or an unreadable one. The rename
    // publishes atomically, but does not serialize independently racing writers.
    let mut unknown = read_keys(path)?;
    unknown.retain(|key| {
        Variant::from_favorite_key(key).is_none_or(|variant| !games.contains(&variant))
    });
    if let Some(parent) = path.parent() {
        solgame_app::files::create_dir_all(parent)?;
    }
    let mut text = format!("{HEADER}\n");
    let chosen = games
        .iter()
        .zip(value)
        .filter(|(_, on)| **on)
        .map(|(variant, _)| variant.favorite_key());
    // Another build may know the entries that this one does not.
    for key in chosen.chain(unknown.iter().map(String::as_str)) {
        text.push_str(key);
        text.push('\n');
    }
    if text.len() > MAX_BYTES {
        return Err(invalid());
    }
    atomic_save(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::variant::VARIANTS;

    #[test]
    fn unknown_repeated_and_cut_off_entries_keep_the_valid_favorites() -> io::Result<()> {
        let dir =
            std::env::temp_dir().join(format!("solgame-favorites-kept-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("favorites.conf");
        let result = (|| {
            let on = |games: &[Variant]| -> Vec<bool> {
                VARIANTS.iter().map(|v| games.contains(v)).collect()
            };
            let both = on(&[Variant::DRAW_ONE, crate::spider_spec("spider-1suit")]);
            std::fs::write(
                &path,
                "solgame-favorites-v1\nfuture-game\nfreecell--ek\nklondike-one\nspider-one\nklondike-one\n",
            )?;
            assert_eq!(read_favorites(&path, &VARIANTS)?, both);
            // Removing one favorite keeps entries that are not in this catalog.
            save_favorites(&path, &VARIANTS, &on(&[crate::spider_spec("spider-1suit")]))?;
            assert_eq!(
                std::fs::read_to_string(&path)?,
                "solgame-favorites-v1\nspider-1suit\nfuture-game\nfreecell--ek\n"
            );
            for (stored, expected) in [
                ("", on(&[])),
                ("solgame-favorites-v1\nklondike-one\nspider-one", both),
                (
                    "solgame-favorites-v1\nklondike-one\nspider-o",
                    on(&[Variant::DRAW_ONE]),
                ),
            ] {
                std::fs::write(&path, stored)?;
                assert_eq!(read_favorites(&path, &VARIANTS)?, expected);
                save_favorites(&path, &VARIANTS, &expected)?;
                assert_eq!(read_favorites(&path, &VARIANTS)?, expected);
                assert!(!std::fs::read_to_string(&path)?.contains("spider-o\n"));
            }
            let future = "solgame-favorites-v2\nklondike-one\n";
            std::fs::write(&path, future)?;
            assert!(save_favorites(&path, &VARIANTS, &on(&[])).is_err());
            assert_eq!(std::fs::read_to_string(&path)?, future);
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }
}
