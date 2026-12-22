//! Games that exist only as shared-engine specs.
//!
//! A spec game has no legacy core engine and no native save opcode: its
//! registry id is its whole identity. Catalog entries, history records,
//! favourites and launch all come from the registry, so adding a game is one
//! `Definition` in `solgame_core::engine::registry` and nothing here.

use solgame_core::engine::{
    freecell::{BAKERS, EIGHT_OFF, FREECELL, SEAHAVEN},
    house_rules,
    klondike::{EASTHAVEN, KLONDIKE_DRAW1, KLONDIKE_DRAW3, RUSSIAN, THOUGHTFUL, WHITEHEAD, YUKON},
    registry::{self, Entry},
    spider::{SPIDER_1SUIT, SPIDER_2SUIT, SPIDER_4SUIT},
};
use std::sync::LazyLock;

/// Registry games that the app still plays through a per-game native table.
pub const NATIVE_IDS: [&str; 11] = [
    KLONDIKE_DRAW1,
    KLONDIKE_DRAW3,
    FREECELL,
    THOUGHTFUL,
    WHITEHEAD,
    EASTHAVEN,
    YUKON,
    RUSSIAN,
    BAKERS,
    EIGHT_OFF,
    SEAHAVEN,
];

/// Storage keys written by earlier builds, and the registry id each one means.
const LEGACY_KEYS: [(&str, &str); 11] = [
    (
        "tripeaks",
        solgame_core::engine::tripeaks::TRIPEAKS_NON_WRAPPING,
    ),
    // Golf used to be a native game with its own history and favourites keys.
    ("golf", solgame_core::engine::golf::GOLF_NON_WRAPPING),
    ("golf-1", solgame_core::engine::golf::GOLF_NON_WRAPPING),
    // So did Pyramid.
    ("pyramid", solgame_core::engine::pyramid::PYRAMID),
    ("pyramid-1", solgame_core::engine::pyramid::PYRAMID),
    // And Spider: favourites used words, history used digits.
    ("spider-one", SPIDER_1SUIT),
    ("spider-two", SPIDER_2SUIT),
    ("spider-four", SPIDER_4SUIT),
    ("spider-1", SPIDER_1SUIT),
    ("spider-2", SPIDER_2SUIT),
    ("spider-4", SPIDER_4SUIT),
];

/// A registered game played only through the shared engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SpecGame(&'static str);

static ALL: LazyLock<Vec<SpecGame>> = LazyLock::new(|| {
    registry::entries()
        .iter()
        .map(|entry| entry.id().as_str())
        .filter(|id| !NATIVE_IDS.contains(id))
        .map(SpecGame)
        .collect()
});

impl SpecGame {
    /// Every spec game, in registry (catalog) order.
    pub fn all() -> &'static [Self] {
        &ALL
    }

    /// The spec game with this registry id, also used as its storage key. A game
    /// with the player's own rules is one too, whatever table its original uses.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::all()
            .iter()
            .copied()
            .find(|game| game.0 == id)
            .or_else(|| {
                house_rules::parts(id)?;
                registry::lookup_str(id).map(|entry| Self(entry.id().as_str()))
            })
    }

    /// Whether this is a built-in game with the player's own rules. Such games
    /// are not in [`SpecGame::all`].
    pub fn has_own_rules(self) -> bool {
        house_rules::parts(self.0).is_some()
    }

    /// The spec game stored under `key`: its registry id, or a key that an
    /// earlier build wrote (TriPeaks was briefly stored as "tripeaks").
    pub fn from_key(key: &str) -> Option<Self> {
        Self::from_id(key).or_else(|| {
            LEGACY_KEYS
                .iter()
                .find(|(old, _)| *old == key)
                .and_then(|(_, id)| Self::from_id(id))
        })
    }

    /// Historical storage keys. Engine save IDs always remain canonical.
    pub fn aliases(self) -> impl Iterator<Item = &'static str> {
        LEGACY_KEYS
            .iter()
            .filter_map(move |&(alias, id)| (id == self.id()).then_some(alias))
    }

    /// Registry id; also the persisted key in history, favourites and recents.
    pub const fn id(self) -> &'static str {
        self.0
    }

    pub fn entry(self) -> &'static Entry {
        registry::lookup_str(self.0).expect("spec games come from the registry")
    }

    pub fn title(self) -> &'static str {
        crate::own_rules::name(self).unwrap_or(self.entry().metadata().name)
    }

    pub fn shuffle_version(self) -> u8 {
        self.entry().spec().shuffle_revision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_rules_are_a_separate_game_with_a_stable_key() {
        let game = SpecGame::from_key("klondike-draw1--d2-r1").unwrap();
        assert_eq!(game.id(), "klondike-draw1--d2-r1");
        assert_eq!(Some(game), SpecGame::from_id("klondike-draw1--d2-r1"));
        assert!(game.has_own_rules());
        assert!(!SpecGame::all().contains(&game));
        assert_eq!(game.title(), "Klondike: draw 2, 1 redeal");
        assert_eq!(SpecGame::from_id("klondike-draw1--d1"), None);
        assert!(!SpecGame::from_id("alaska").unwrap().has_own_rules());
    }

    #[test]
    fn every_registered_game_is_native_or_spec_exactly_once() {
        for id in NATIVE_IDS {
            assert!(registry::lookup_str(id).is_some(), "{id}");
            assert!(SpecGame::from_id(id).is_none());
        }
        assert_eq!(
            NATIVE_IDS.len() + SpecGame::all().len(),
            registry::entries().len()
        );
        assert_eq!(
            SpecGame::from_key("tripeaks"),
            SpecGame::from_id("tripeaks-non-wrapping")
        );
        assert!(SpecGame::from_id("tripeaks").is_none());
        for (alias, id) in LEGACY_KEYS {
            assert!(registry::lookup_str(alias).is_none());
            assert_eq!(
                SpecGame::from_key(alias),
                Some(SpecGame::from_id(id).unwrap())
            );
        }
        for game in SpecGame::all() {
            assert_eq!(SpecGame::from_id(game.id()), Some(*game));
            assert_eq!(SpecGame::from_key(game.id()), Some(*game));
            assert!(!game.title().is_empty());
        }
    }
}
