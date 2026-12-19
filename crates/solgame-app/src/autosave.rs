//! Automatic slots are separate from the manual checkpoint. Only registered
//! game IDs can select a slot, including Klondike's distinct Vegas profiles.
use crate::{
    appearance::{atomic_save, user_config},
    variant::{Variant, VARIANTS},
    PreparedCheckpoint,
};
use solgame_app::{
    history::History,
    resume::{Saved, Store},
};
use solgame_core::{
    engine::{
        klondike::{VEGAS_DRAW1, VEGAS_DRAW3},
        save::SaveGame,
    },
    scoring::Mode,
};
use std::io;

pub fn id(variant: Variant, mode: Mode) -> &'static str {
    match (variant, mode) {
        (Variant::DrawOne, Mode::Vegas) => VEGAS_DRAW1,
        (Variant::DrawThree, Mode::Vegas) => VEGAS_DRAW3,
        _ => variant.spec().id.as_str(),
    }
}

pub fn remember(game: &str) -> io::Result<()> {
    let path = user_config("last-game").ok_or_else(|| io::Error::other("no config directory"))?;
    std::fs::create_dir_all(path.parent().unwrap())?;
    atomic_save(&path, game.as_bytes())
}

pub fn last() -> Option<(Variant, String)> {
    let path = user_config("last-game")?;
    if std::fs::symlink_metadata(&path)
        .ok()
        .is_some_and(|m| m.is_file() && m.len() <= 64)
    {
        if let Ok(key) = std::fs::read_to_string(path) {
            if let Some(v) = VARIANTS
                .into_iter()
                .find(|&v| [id(v, Mode::None), id(v, Mode::Vegas)].contains(&key.as_str()))
            {
                return Some((v, key));
            }
        }
    }
    None
}

fn read(store: &Store, game: &str) -> Result<Option<Saved>, String> {
    let saved = store.load_any().map_err(|e| e.to_string())?;
    if let Some(Saved::Generic(save)) = &saved {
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

#[test]
fn empty_wrong_game_and_corrupt_slots_are_never_consumed() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-preserve-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("slot.bin");
    let store = Store::new(path.clone());
    let history = Ok(History::new(dir.join("history")));
    let mut t = crate::Table::new(5);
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
