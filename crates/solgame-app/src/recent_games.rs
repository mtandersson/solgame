use crate::{
    appearance::{atomic_save, user_config},
    variant::Variant,
};
use std::io::{self, Read};
use std::path::Path;

const HEADER: &str = "solgame-recent-v1";
const MAX_BYTES: usize = 256;

pub fn load() -> Vec<Variant> {
    user_config("recent-games.conf")
        .and_then(|path| read(&path).ok())
        .unwrap_or_default()
}

/// The patience to preselect when the app opens without a deal to resume:
/// the last one played, or `fallback` on a first launch.
pub fn opening_choice(recent: &[Variant], fallback: Variant) -> Variant {
    recent.first().copied().unwrap_or(fallback)
}

/// Observe the variant currently on the board, not the catalog selection.
pub fn observe_launch(previous: &mut Option<Variant>, variant: Variant) {
    if previous.replace(variant) != Some(variant) {
        if let Some(path) = user_config("recent-games.conf") {
            if let Err(error) = record(&path, variant) {
                eprintln!("Could not record recently played game: {error}");
            }
        }
    }
}

fn read(path: &Path) -> io::Result<Vec<Variant>> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid recent-games list");
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() || metadata.len() > MAX_BYTES as u64 {
        return Err(invalid());
    }
    let mut input = String::new();
    std::fs::File::open(path)?
        .take(MAX_BYTES as u64 + 1)
        .read_to_string(&mut input)?;
    if input.len() > MAX_BYTES || !input.ends_with('\n') {
        return Err(invalid());
    }
    let mut lines = input.lines();
    if lines.next() != Some(HEADER) {
        return Err(invalid());
    }
    let mut recent = Vec::new();
    for line in lines {
        let variant = Variant::from_favorite_key(line).ok_or_else(invalid)?;
        if recent.contains(&variant) {
            return Err(invalid());
        }
        recent.push(variant);
    }
    Ok(recent)
}

fn record(path: &Path, variant: Variant) -> io::Result<()> {
    // Refuse to overwrite unknown or malformed data. Like favorites, this
    // uses atomic replacement but does not serialize concurrent writers.
    let mut recent = read(path)?;
    if recent.first() == Some(&variant) {
        return Ok(());
    }
    recent.retain(|&old| old != variant);
    recent.insert(0, variant);
    let mut text = format!("{HEADER}\n");
    for variant in recent {
        text.push_str(variant.favorite_key());
        text.push('\n');
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    atomic_save(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pyramid() -> Variant {
        Variant::from_favorite_key("pyramid").expect("the old Pyramid key still resolves")
    }

    #[test]
    fn list_persists_distinct_variants_newest_first_and_preserves_unknown_bytes() -> io::Result<()>
    {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("solgame-recent-{}-{nonce}", std::process::id()));
        let path = dir.join("recent-games.conf");
        let result = (|| {
            assert!(read(&path)?.is_empty());
            for variant in [
                Variant::DrawOne,
                pyramid(),
                Variant::DrawOne,
                Variant::FreeCell,
            ] {
                record(&path, variant)?;
            }
            assert_eq!(
                read(&path)?,
                [Variant::FreeCell, Variant::DrawOne, pyramid()]
            );
            record(&path, Variant::FreeCell)?;
            assert_eq!(
                read(&path)?,
                [Variant::FreeCell, Variant::DrawOne, pyramid()]
            );
            let unknown = b"solgame-recent-v2\nfuture-variant\n";
            std::fs::write(&path, unknown)?;
            assert!(record(&path, Variant::SpiderOneSuit).is_err());
            assert_eq!(std::fs::read(&path)?, unknown);
            Ok(())
        })();
        if path.exists() {
            std::fs::remove_file(path)?;
            std::fs::remove_dir(dir)?;
        }
        result
    }

    #[test]
    fn opening_choice_is_the_last_played_patience_or_the_fallback() {
        assert_eq!(opening_choice(&[], Variant::DrawOne), Variant::DrawOne);
        assert_eq!(
            opening_choice(&[pyramid(), Variant::FreeCell], Variant::DrawOne),
            pyramid()
        );
    }
}
