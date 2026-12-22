//! Automatic slots are separate from the manual checkpoint. Only registered
//! game IDs can select a slot, including Klondike's distinct Vegas profiles.
use crate::{
    appearance::{atomic_save, user_config},
    variant::{Variant, VARIANTS},
    PreparedCheckpoint,
};
#[cfg(any(test, target_arch = "wasm32"))]
use solgame_app::platform::Closing;
use solgame_app::{
    files as fs,
    history::{AttemptId, History},
    resume::Store,
    spec_game::SpecGame,
};
use solgame_core::engine::Game as _;
use solgame_core::{
    engine::{
        klondike::{VEGAS_DRAW1, VEGAS_DRAW3},
        save::SaveGame,
    },
    scoring::Mode,
};
use std::{
    io::{self, Read},
    path::Path,
};

pub fn id(variant: Variant, mode: Mode) -> &'static str {
    match (variant, mode) {
        (Variant::DRAW_ONE, Mode::Vegas) => VEGAS_DRAW1,
        (Variant::DRAW_THREE, Mode::Vegas) => VEGAS_DRAW3,
        _ => variant.spec().id.as_str(),
    }
}

pub fn remember(save: &SaveGame) -> io::Result<()> {
    let path = user_config("last-game").ok_or_else(|| io::Error::other("no config directory"))?;
    solgame_app::files::create_dir_all(path.parent().unwrap())?;
    atomic_save(&path, token(save).as_bytes())
}

const HEADER: &str = "solgame-last-v1";
const LIMIT: usize = 512;

fn token(save: &SaveGame) -> String {
    use std::fmt::Write as _;
    let mut text = format!("{HEADER}\n{}\n", save.deal.game);
    for byte in &save.attempt {
        write!(&mut text, "{byte:02x}").expect("String write");
    }
    text.push('\n');
    text
}

fn read_record(path: &Path) -> io::Result<Option<String>> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if !meta.is_file() || meta.len() > LIMIT as u64 {
        return Err(io::Error::other("Invalid last-game record"));
    }
    let mut record = String::new();
    fs::File::open(path)?
        .take(LIMIT as u64 + 1)
        .read_to_string(&mut record)?;
    if record.len() > LIMIT {
        return Err(io::Error::other("Invalid last-game record"));
    }
    Ok(Some(record))
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub fn restore_last(
    enabled: bool,
    history: &io::Result<History>,
) -> Result<Option<PreparedCheckpoint>, String> {
    let Some(path) = user_config("last-game") else {
        return Ok(None);
    };
    load_last(enabled, &path, history, Store::for_game)
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn load_last(
    enabled: bool,
    path: &std::path::Path,
    history: &io::Result<History>,
    slot: impl FnOnce(&str) -> io::Result<Store>,
) -> Result<Option<PreparedCheckpoint>, String> {
    if !enabled {
        return Ok(None);
    }
    let Some(record) = read_record(path).map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    let game_id = marker_id(&record)?;
    // Legacy marker IDs never pinned the attempt. It could be an older
    // save of the same game, so leave it for an explicit catalog continuation.
    if record == game_id {
        return Ok(None);
    }
    let store = slot(game_id).map_err(|e| e.to_string())?;
    let Some(save) = store.load().map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    if save.deal.game.as_str() != game_id || record != token(&save) {
        return Err("Last-game record and checkpoint do not match".into());
    }
    // Keep the valid save on disk; quit or switch will update it, and winning
    // or an explicit replacement already clears it through the active loop.
    unfinished(save, history)
}

/// The deal in `save`, unless it has ended.
fn unfinished(
    save: SaveGame,
    history: &io::Result<History>,
) -> Result<Option<PreparedCheckpoint>, String> {
    if let Some(attempt) = AttemptId::from_bytes(&save.attempt) {
        if history
            .as_ref()
            .map_err(ToString::to_string)?
            .get(attempt)
            .map_err(|err| err.to_string())?
            .is_some()
        {
            return Ok(None);
        }
    }
    match save.replay() {
        Ok(game) if game.outcome() == solgame_core::engine::Outcome::Playing => (),
        Ok(_) | Err(solgame_core::engine::save::SaveError::AlreadyFinished) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    }
    PreparedCheckpoint::prepare(save, history, false).map(Some)
}

/// A browser closes a page without telling the program, so there the deal on the
/// table is kept after every change instead of on exit. It has a file of its own:
/// the slots hold only deals the player has left, and there is no last-game record.
#[cfg(any(test, target_arch = "wasm32"))]
pub struct TableFile {
    store: io::Result<Store>,
    /// What `update` last saw: the deal without its exact time, how many
    /// `TIME_STEP_MS` it has lasted, focus, and the setting.
    seen: Option<(Option<SaveGame>, u64, bool, bool)>,
    /// Whether the file holds a deal written here.
    written: bool,
    closing: Closing,
}

/// The most played time that closing a tab can lose.
#[cfg(any(test, target_arch = "wasm32"))]
const TIME_STEP_MS: u64 = 5_000;

#[cfg(any(test, target_arch = "wasm32"))]
impl TableFile {
    #[cfg(target_arch = "wasm32")]
    pub fn for_user() -> Self {
        Self::new(
            solgame_app::files::data_dir()
                .map(|dir| Store::new(dir.join("table.bin")))
                .ok_or_else(|| io::Error::other("no data directory")),
        )
    }

    fn new(store: io::Result<Store>) -> Self {
        Self {
            store,
            seen: None,
            written: false,
            closing: Closing::LosesNothing,
        }
    }

    pub fn restore(
        &self,
        enabled: bool,
        history: &io::Result<History>,
    ) -> Result<Option<PreparedCheckpoint>, String> {
        if !enabled {
            return Ok(None);
        }
        let store = self.store.as_ref().map_err(ToString::to_string)?;
        match store.load().map_err(|e| e.to_string())? {
            Some(save) => unfinished(save, history),
            None => Ok(None),
        }
    }

    /// Called every frame with the unfinished deal on the table, if any.
    pub fn update(
        &mut self,
        deal: Option<Result<SaveGame, String>>,
        focused: bool,
        enabled: bool,
    ) -> Closing {
        let (deal, error) = match deal {
            Some(Ok(save)) => (Some(save), None),
            Some(Err(error)) => (None, Some(error)),
            None => (None, None),
        };
        // Hiding or closing a tab stops the frames at once, so the time played
        // is kept now and then too, and when the page loses focus.
        let steps = deal
            .as_ref()
            .map_or(0, |save| save.elapsed_ms / TIME_STEP_MS);
        let timeless = deal.clone().map(|save| SaveGame {
            elapsed_ms: 0,
            ..save
        });
        if let Some(error) = error {
            // Too long to save: an earlier position is better than none.
            if self.closing != Closing::Loses {
                eprintln!("Could not keep the deal: {error}");
            }
            self.seen = None;
            self.closing = Closing::Loses;
            return self.closing;
        }
        let now = Some((timeless, steps, focused, enabled));
        if self.seen == now {
            return self.closing;
        }
        self.seen = now;
        self.closing = match deal {
            Some(save) if enabled => match self.write(&save) {
                Ok(()) => Closing::Kept,
                Err(error) => {
                    eprintln!("Could not keep the deal: {error}");
                    Closing::Loses
                }
            },
            other => {
                self.clear();
                if other.is_some() {
                    Closing::Loses
                } else {
                    Closing::LosesNothing
                }
            }
        };
        self.closing
    }

    fn write(&mut self, save: &SaveGame) -> Result<(), String> {
        let store = self.store.as_ref().map_err(ToString::to_string)?;
        // The store never replaces a file it cannot read, but in a browser the
        // player has no way to remove it, and no deal would be kept again.
        // A file in the old format is left to the store, which moves it aside.
        if !self.written
            && !store.is_outdated().map_err(|e| e.to_string())?
            && store.load().is_err()
        {
            store.clear().map_err(|e| e.to_string())?;
        }
        store.save_generic(save).map_err(|e| e.to_string())?;
        self.written = true;
        Ok(())
    }

    /// Only ever removes a deal written here, not a file that could not be read.
    fn clear(&mut self) {
        if let (true, Ok(store)) = (self.written, &self.store) {
            match store.clear() {
                Ok(()) => self.written = false,
                Err(error) => eprintln!("Could not forget the last deal: {error}"),
            }
        }
    }
}

fn marker_id(record: &str) -> Result<&str, String> {
    // IDs written by #178 remain compatible. New records also pin the attempt.
    let mut lines = record.lines();
    let first = lines.next().ok_or("Missing last game")?;
    let game_id = if first == HEADER {
        let game_id = lines.next().ok_or("Missing last game")?;
        let identity = lines.next().ok_or("Missing last attempt")?;
        if identity.is_empty()
            || identity.len() % 2 != 0
            || !identity.bytes().all(|b| b.is_ascii_hexdigit())
            || lines.next().is_some()
        {
            return Err("Invalid last-game record".into());
        }
        game_id
    } else if record == first {
        first
    } else {
        return Err("Invalid legacy last-game record".into());
    };
    if !VARIANTS
        .iter()
        .copied()
        .chain(SpecGame::from_id(game_id).map(Variant::Spec))
        .any(|v| [id(v, Mode::None), id(v, Mode::Vegas)].contains(&game_id))
    {
        return Err("Invalid last-game record".into());
    }
    Ok(game_id)
}

fn forget_record(path: &std::path::Path) -> io::Result<()> {
    match solgame_app::files::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}
pub fn retire_readable_last() -> io::Result<()> {
    let Some(path) = user_config("last-game") else {
        return Ok(());
    };
    retire_at(&path, Store::for_game)
}

fn retire_at(path: &Path, slot: impl FnOnce(&str) -> io::Result<Store>) -> io::Result<()> {
    let Some(record) = read_record(path)? else {
        return Ok(());
    };
    let Ok(game_id) = marker_id(&record) else {
        return Ok(());
    };
    if let Some(save) = slot(game_id)?.load()? {
        if save.deal.game.as_str() != game_id || (record != game_id && record != token(&save)) {
            return Ok(());
        }
        match save.replay() {
            Ok(_) | Err(solgame_core::engine::save::SaveError::AlreadyFinished) => (),
            Err(_) => return Ok(()),
        }
    }
    forget_record(path)
}

pub fn read(store: &Store, game: &str) -> Result<Option<SaveGame>, String> {
    // A slot in the old format holds nothing to resume. It must not stop a
    // switch or an exit: the next deal kept here moves the file aside.
    if store.is_outdated().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    let saved = store.load().map_err(|e| e.to_string())?;
    if let Some(save) = &saved {
        if save.deal.game.as_str() != game {
            return Err("Saved game does not match the slot".into());
        }
        save.replay().map_err(|e| e.to_string())?;
    }
    Ok(saved)
}

pub fn keep(store: &Store, save: &SaveGame) -> Result<(), String> {
    if save.actions.is_empty() {
        return Ok(());
    }
    read(store, save.deal.game.as_str())?;
    store.save_generic(save).map_err(|e| e.to_string())
}

pub fn take(
    store: &Store,
    game: &str,
    history: &io::Result<History>,
    unrecorded: bool,
) -> Result<Option<PreparedCheckpoint>, String> {
    let Some(saved) = read(store, game)? else {
        return Ok(None);
    };
    let ready = PreparedCheckpoint::prepare(saved, history, unrecorded)?;
    store.clear().map_err(|e| e.to_string())?;
    Ok(Some(ready))
}

/// An explicit new deal discards only a readable save of the intended game.
pub fn discard(store: &Store, game: &str) -> Result<(), String> {
    if read(store, game)?.is_some() {
        store.clear().map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn holds(saved: &SaveGame, attempt: AttemptId) -> bool {
    saved.attempt == attempt.to_bytes()
}

/// A deal that ended takes its own save with it, not that of another deal.
pub fn discard_attempt(store: &Store, game: &str, ended: AttemptId) -> Result<(), String> {
    if read(store, game)?.is_some_and(|saved| holds(&saved, ended)) {
        store.clear().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// A resumed attempt's clock is already running, so its time lies between the
/// saved value and that value plus the real time since just before `resuming`.
#[cfg(test)]
fn assert_resumed_clock(actual_ms: u64, saved_ms: u64, resuming: std::time::Instant) {
    let latest = saved_ms + resuming.elapsed().as_millis() as u64;
    assert!(
        (saved_ms..=latest).contains(&actual_ms),
        "resumed clock {actual_ms} ms is outside {saved_ms}..={latest} ms"
    );
}

/// The same save apart from its running clock; see `assert_resumed_clock`.
#[cfg(test)]
pub(crate) fn assert_resumed_save(
    mut actual: SaveGame,
    saved: &SaveGame,
    resuming: std::time::Instant,
) {
    assert_resumed_clock(actual.elapsed_ms, saved.elapsed_ms, resuming);
    actual.elapsed_ms = saved.elapsed_ms;
    assert_eq!(&actual, saved);
}

#[test]
fn a_slot_in_the_old_format_counts_as_empty_and_is_moved_aside() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-old-slot-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("slot.bin");
    let old = b"SOLGAME-RESUME-2\nanything";
    std::fs::write(&path, old)?;
    let store = Store::new(path.clone());
    let history = Ok(History::new(dir.join("history")));
    assert!(read(&store, "freecell").unwrap().is_none());
    assert!(take(&store, "freecell", &history, false).unwrap().is_none());
    discard(&store, "freecell").unwrap();
    discard_attempt(&store, "freecell", AttemptId::new()).unwrap();
    assert_eq!(std::fs::read(&path)?, old);
    let mut t = solgame_app::generic_table::GenericTable::new("freecell", 5)?;
    let first = t.game.legal_actions()[0];
    t.execute(first).unwrap();
    keep(&store, &t.save()?).unwrap();
    assert!(read(&store, "freecell").unwrap().is_some());
    assert_eq!(std::fs::read(dir.join("slot.old"))?, old);
    // The browser's table file clears what it cannot read, but not an old save.
    let table_path = dir.join("table.bin");
    std::fs::write(&table_path, old)?;
    let mut file = TableFile::new(Ok(Store::new(table_path)));
    file.write(&t.save()?).unwrap();
    assert_eq!(std::fs::read(dir.join("table.old"))?, old);
    std::fs::remove_dir_all(dir)
}

#[test]
fn empty_wrong_game_and_corrupt_slots_are_never_consumed() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-preserve-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("slot.bin");
    let store = Store::new(path.clone());
    let history = Ok(History::new(dir.join("history")));
    let mut t = solgame_app::generic_table::GenericTable::new("klondike-draw1", 5)?;
    keep(&store, &t.save()?).unwrap();
    assert!(!store.exists());
    t.draw();
    let save = t.save()?;
    let game = save.deal.game.as_str();
    keep(&store, &save).unwrap();
    let bytes = std::fs::read(&path)?;
    assert!(take(&store, "freecell", &history, false).is_err());
    assert!(discard(&store, "freecell").is_err());
    assert_eq!(std::fs::read(&path)?, bytes);
    discard(&store, game).unwrap();
    assert!(!store.exists());
    std::fs::write(&path, b"broken")?;
    assert!(take(&store, game, &history, false).is_err());
    assert!(keep(&store, &save).is_err());
    assert!(discard(&store, game).is_err());
    assert_eq!(std::fs::read(&path)?, b"broken");
    std::fs::remove_dir_all(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::column_spot;
    use solgame_app::generic_table::{GenericTable, Spot};
    use solgame_app::history::{AttemptId, Deal, Variant, Win};
    use solgame_core::engine::ZoneRole;
    use solgame_core::{scoring::Mode, DrawProfile};
    use std::time::Instant;

    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn exact_last_game_or_chooser_preserves_other_and_corrupt_saves(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let temp = Scratch(
            std::env::temp_dir().join(format!("solgame-startup-{}-{nonce}", std::process::id())),
        );
        fs::create_dir(&temp.0)?;
        let root = temp.0.as_path();
        let marker = root.join("last-game.conf");
        let slot = |id: &str| Store::in_dir(root, id);
        let history = Ok(History::new(root.join("history")));
        let load = |enabled| load_last(enabled, &marker, &history, slot).map_err(io::Error::other);

        let mut vegas = GenericTable::classic(DrawProfile::Three, 19, Mode::Vegas)?;
        vegas.draw();
        let vegas = vegas.save()?;
        slot(vegas.deal.game.as_str())?.save_generic(&vegas)?;
        assert!(load(true)?.is_none(), "other slots are not a fallback");
        fs::write(&marker, vegas.deal.game.as_str())?;
        assert!(
            load(true)?.is_none(),
            "legacy IDs cannot prove the last attempt"
        );
        assert!(slot(vegas.deal.game.as_str())?.exists());
        fs::write(&marker, token(&vegas))?;
        let resuming = Instant::now();
        let Some(PreparedCheckpoint(restored)) = load(true)? else {
            panic!("expected Vegas")
        };
        assert_eq!(restored.scoring_mode(), Mode::Vegas);
        assert_resumed_save(restored.save()?, &vegas, resuming);

        let mut free = GenericTable::new("freecell", 5)?;
        let cell = Spot {
            zone: free.game.spec().zones_of(ZoneRole::Cell)[0],
            index: 0,
        };
        free.transfer(column_spot(&free, 3, 6), cell);
        let mut save = free.save()?;
        save.elapsed_ms = 9_876;
        assert!(!save.actions.is_empty());
        slot(save.deal.game.as_str())?.save_generic(&save)?;
        fs::write(&marker, token(&save))?;
        assert!(load(false)?.is_none());
        let resuming = Instant::now();
        let Some(PreparedCheckpoint(mut resumed)) = load(true)? else {
            panic!("expected FreeCell")
        };
        assert_eq!(resumed.game.zone(cell.zone), free.game.zone(cell.zone));
        let restored = resumed.save()?;
        assert_eq!(restored.deal.seed, save.deal.seed);
        assert_resumed_clock(restored.elapsed_ms, save.elapsed_ms, resuming);
        assert_eq!(restored.actions, save.actions);
        resumed.undo();
        assert!(resumed.save()?.actions.is_empty());

        let free_slot = slot(save.deal.game.as_str())?;
        let mut different = save.clone();
        different.attempt = vegas.attempt.clone();
        free_slot.save_generic(&different)?;
        assert!(
            load(true).is_err(),
            "same game but a different attempt cannot be substituted"
        );
        free_slot.clear()?;
        assert!(
            load(true)?.is_none(),
            "a missing last slot does not fall back"
        );
        let raw_slot = root.join(format!("{}.bin", save.deal.game));
        fs::write(&raw_slot, b"broken")?;
        assert!(load(true).is_err());
        assert_eq!(fs::read(&raw_slot)?, b"broken");
        assert_eq!(fs::read_to_string(&marker)?, token(&save));
        assert!(retire_at(&marker, slot).is_err());
        assert_eq!(fs::read_to_string(&marker)?, token(&save));
        assert_eq!(fs::read(&raw_slot)?, b"broken");

        free_slot.clear()?;
        slot(save.deal.game.as_str())?.save_generic(&save)?;
        fs::write(&marker, token(&save))?;
        history.as_ref().unwrap().record(Win {
            attempt: AttemptId::from_bytes(&save.attempt).unwrap(),
            deal: Deal {
                variant: Variant::from_game_id("freecell").unwrap(),
                seed: save.deal.seed,
                shuffle_version: save.deal.shuffle_revision,
            },
            moves: 1,
            elapsed_ms: save.elapsed_ms,
            score: None,
        })?;
        assert!(
            load(true)?.is_none(),
            "an already-recorded win is not reopened"
        );
        assert!(free_slot.exists());
        retire_at(&marker, slot)?;
        assert!(
            load(true)?.is_none(),
            "a finished last session retires its marker"
        );
        assert!(slot(vegas.deal.game.as_str())?.exists());
        Ok(())
    }

    #[test]
    fn the_deal_on_the_table_is_kept_as_it_changes() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("solgame-table-file-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let path = root.join("table.bin");
        let history = Ok(History::new(root.join("history")));
        let mut file = TableFile::new(Ok(Store::new(path.clone())));
        let restored = || {
            let file = TableFile::new(Ok(Store::new(path.clone())));
            let saved = file.restore(true, &history).unwrap();
            saved.map(|PreparedCheckpoint(table)| table.save().unwrap())
        };

        // An unreadable file from an earlier visit stays until there is a new deal.
        fs::create_dir_all(&root)?;
        fs::write(&path, b"broken")?;
        assert!(file.restore(true, &history).is_err());
        assert_eq!(file.update(None, true, true), Closing::LosesNothing);
        assert_eq!(fs::read(&path)?, b"broken");

        let line = |cell: usize| {
            let mut free = GenericTable::new("freecell", 5).unwrap();
            let zone = free.game.spec().zones_of(ZoneRole::Cell)[0];
            free.transfer(column_spot(&free, 3, 6), Spot { zone, index: 0 });
            if cell == 1 {
                free.undo();
                free.transfer(column_spot(&free, 4, 6), Spot { zone, index: 0 });
            }
            free.save().unwrap()
        };
        let first = line(0);
        let mut other = line(1);
        other.attempt = first.attempt.clone();
        assert_ne!(first.actions, other.actions);
        for save in [&first, &other] {
            let closing = file.update(Some(Ok(save.clone())), true, true);
            assert_eq!(closing, Closing::Kept);
            assert_eq!(restored().unwrap().actions, save.actions, "same length");
        }

        // Time is written in steps and when the page loses focus, not every frame.
        let mut later = other.clone();
        later.elapsed_ms = 3 * TIME_STEP_MS;
        file.update(Some(Ok(later.clone())), true, true);
        assert!(restored().unwrap().elapsed_ms >= later.elapsed_ms);
        let written = fs::read(&path)?;
        later.elapsed_ms += TIME_STEP_MS - 1;
        file.update(Some(Ok(later.clone())), true, true);
        assert_eq!(fs::read(&path)?, written);
        file.update(Some(Ok(later.clone())), false, true);
        assert!(restored().unwrap().elapsed_ms >= later.elapsed_ms);

        // A deal that cannot be saved leaves the last good position.
        let failed = file.update(Some(Err("too long".into())), true, true);
        assert_eq!(failed, Closing::Loses);
        assert_eq!(restored().unwrap().actions, later.actions);

        // Switched off, nothing is kept and closing loses the deal.
        let off = file.update(Some(Ok(later.clone())), true, false);
        assert_eq!(off, Closing::Loses);
        assert!(restored().is_none());
        assert_eq!(file.update(Some(Ok(later)), true, true), Closing::Kept);
        assert_eq!(file.update(None, true, true), Closing::LosesNothing);
        assert!(restored().is_none());
        fs::remove_dir_all(&root)
    }
}
