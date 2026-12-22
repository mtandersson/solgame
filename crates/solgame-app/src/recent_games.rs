use crate::{
    appearance::{atomic_save, user_config},
    variant::Variant,
};
use std::io::{self, Read};
use std::path::Path;

const HEADER: &str = "solgame-recent-v1";
/// Shared by the reader and the writer: a list the writer produced must always
/// be readable. Roomy enough for every game in the catalog.
const MAX_BYTES: usize = 64 * 1024;

pub fn load() -> Vec<Variant> {
    user_config("recent-games.conf")
        .and_then(|path| read(&path).ok())
        .map(|keys| known(&keys))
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

/// The stored keys, newest first, including any this build does not know.
fn read(path: &Path) -> io::Result<Vec<String>> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid recent-games list");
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

/// The games this build knows, each once, at its most recent position.
fn known(keys: &[String]) -> Vec<Variant> {
    let mut recent = Vec::new();
    for variant in keys
        .iter()
        .filter_map(|key| Variant::from_favorite_key(key))
    {
        if !recent.contains(&variant) {
            recent.push(variant);
        }
    }
    recent
}

fn record(path: &Path, variant: Variant) -> io::Result<()> {
    // Refuse to overwrite a file in another format. Like favorites, this
    // uses atomic replacement but does not serialize concurrent writers.
    let mut keys = read(path)?;
    if keys.first().map(String::as_str) == Some(variant.favorite_key()) {
        return Ok(());
    }
    // An older key for the same game goes too; keys unknown here are kept, since
    // another build may know them.
    keys.retain(|key| Variant::from_favorite_key(key) != Some(variant));
    keys.insert(0, variant.favorite_key().to_string());
    if let Some(parent) = path.parent() {
        solgame_app::files::create_dir_all(parent)?;
    }
    atomic_save(path, encode(&keys).as_bytes())
}

/// The oldest keys are dropped rather than writing more than `read` accepts.
fn encode(keys: &[String]) -> String {
    let mut text = format!("{HEADER}\n");
    for key in keys {
        if text.len() + key.len() + 1 > MAX_BYTES {
            break;
        }
        text.push_str(key);
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::variant::VARIANTS;

    fn pyramid() -> Variant {
        Variant::from_favorite_key("pyramid").expect("the old Pyramid key still resolves")
    }

    /// Runs `test` with a path in a fresh directory that is removed afterwards.
    fn with_list(name: &str, test: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "solgame-recent-{name}-{}-{nonce}",
            std::process::id()
        ));
        let result = test(&dir.join("recent-games.conf"));
        if dir.exists() {
            std::fs::remove_dir_all(dir)?;
        }
        result
    }

    fn recent(path: &Path) -> io::Result<Vec<Variant>> {
        read(path).map(|keys| known(&keys))
    }

    #[test]
    fn list_persists_distinct_variants_newest_first_and_preserves_unknown_bytes() -> io::Result<()>
    {
        with_list("order", |path| {
            assert!(read(path)?.is_empty());
            for variant in [
                Variant::DRAW_ONE,
                pyramid(),
                Variant::DRAW_ONE,
                crate::spider_spec("freecell"),
                crate::spider_spec("freecell"),
            ] {
                record(path, variant)?;
            }
            assert_eq!(
                recent(path)?,
                [crate::spider_spec("freecell"), Variant::DRAW_ONE, pyramid()]
            );
            let unknown = b"solgame-recent-v2\nfuture-variant\n";
            std::fs::write(path, unknown)?;
            assert!(record(path, crate::spider_spec("spider-1suit")).is_err());
            assert_eq!(std::fs::read(path)?, unknown);
            Ok(())
        })
    }

    /// The 260-byte list from #810, which the old 256-byte limit rejected.
    #[test]
    fn a_list_of_twenty_three_games_loads_and_keeps_recording() -> io::Result<()> {
        let stored = "solgame-recent-v1\nfreecell\nemperor\ntrefoil\ngaps\nsimple-simon\n\
            moon-ladder\naccordion\naces-up\nevening-star\nwhitehead\npyramid\nbristol\n\
            robert\nspider-one\ndouble-klondike\nthoughtful\ncorner-suite\nsimple-pairs\n\
            cruel\nalaska\nklondike-one\ngolf-non-wrapping\nklondike-three\n";
        assert_eq!(stored.len(), 260);
        with_list("real", |path| {
            std::fs::create_dir_all(path.parent().unwrap())?;
            std::fs::write(path, stored)?;
            let before = recent(path)?;
            assert_eq!(before.len(), 23);
            assert_eq!(before[0], crate::spider_spec("freecell"));
            record(path, Variant::from_favorite_key("yukon").unwrap())?;
            let after = recent(path)?;
            assert_eq!(after[0], Variant::from_favorite_key("yukon").unwrap());
            assert_eq!(after[1..], before);
            Ok(())
        })
    }

    #[test]
    fn unknown_and_repeated_entries_do_not_block_recording() -> io::Result<()> {
        with_list("unknown", |path| {
            std::fs::create_dir_all(path.parent().unwrap())?;
            std::fs::write(
                path,
                "solgame-recent-v1\nfuture-game\nfreecell\npyramid\nfreecell\n",
            )?;
            assert_eq!(recent(path)?, [crate::spider_spec("freecell"), pyramid()]);
            record(path, crate::spider_spec("freecell"))?;
            assert_eq!(
                std::fs::read_to_string(path)?,
                "solgame-recent-v1\nfreecell\nfuture-game\npyramid\n"
            );
            Ok(())
        })
    }

    #[test]
    fn empty_and_cut_off_lists_recover() -> io::Result<()> {
        with_list("cut-off", |path| {
            std::fs::create_dir_all(path.parent().unwrap())?;
            for (stored, expected) in [
                ("", "solgame-recent-v1\nfreecell\n"),
                (
                    "solgame-recent-v1\npyramid\nklondike-o",
                    "solgame-recent-v1\nfreecell\npyramid\n",
                ),
                (
                    "solgame-recent-v1\npyramid",
                    "solgame-recent-v1\nfreecell\npyramid\n",
                ),
            ] {
                std::fs::write(path, stored)?;
                record(path, crate::spider_spec("freecell"))?;
                assert_eq!(std::fs::read_to_string(path)?, expected);
            }
            Ok(())
        })
    }

    #[test]
    fn the_whole_catalog_fits_and_the_writer_stays_within_the_read_limit() {
        let all: Vec<String> = VARIANTS
            .iter()
            .map(|variant| variant.favorite_key().to_string())
            .collect();
        assert_eq!(encode(&all).lines().count(), all.len() + 1);
        let many: Vec<String> = (0..20_000).map(|n| format!("game-{n}")).collect();
        let text = encode(&many);
        assert!(text.len() <= MAX_BYTES);
        assert!(text.starts_with("solgame-recent-v1\ngame-0\n") && text.ends_with('\n'));
    }

    #[test]
    fn opening_choice_is_the_last_played_patience_or_the_fallback() {
        assert_eq!(opening_choice(&[], Variant::DRAW_ONE), Variant::DRAW_ONE);
        assert_eq!(
            opening_choice(
                &[pyramid(), crate::spider_spec("freecell")],
                Variant::DRAW_ONE
            ),
            pyramid()
        );
    }
}
