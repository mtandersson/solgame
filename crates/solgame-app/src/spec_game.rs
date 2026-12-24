//! Games that exist only as shared-engine specs.
//!
//! A spec game has no legacy core engine and no native save opcode: its
//! registry id is its whole identity. Catalog entries, history records,
//! favourites and launch all come from the registry, so adding a game is one
//! `Definition` in `solgame_core::engine::registry` and nothing here.

use solgame_core::engine::{
    house_rules,
    klondike::{KLONDIKE_DRAW1, KLONDIKE_DRAW3, VEGAS_DRAW1, VEGAS_DRAW3},
    registry::{self, Entry, Metadata, Navigation},
    spider::{SPIDER_1SUIT, SPIDER_2SUIT, SPIDER_4SUIT},
    GameSpec,
};
use solgame_core::DrawProfile;
use std::sync::LazyLock;

/// Storage keys written by earlier builds, and the registry id each one means.
const LEGACY_KEYS: [(&str, &str); 16] = [
    // The same game had two names for a few hours.
    ("old-carlton", "lexington-harp"),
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
    // And classic Klondike.
    ("klondike-one", KLONDIKE_DRAW1),
    ("klondike-three", KLONDIKE_DRAW3),
    ("klondike-1", KLONDIKE_DRAW1),
    ("klondike-3", KLONDIKE_DRAW3),
];

/// A registered game played only through the shared engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SpecGame(&'static str);

static ALL: LazyLock<Vec<SpecGame>> = LazyLock::new(|| {
    registry::entries()
        .iter()
        .map(|entry| SpecGame(entry.id().as_str()))
        .collect()
});

impl SpecGame {
    pub const DRAW_ONE: Self = Self(KLONDIKE_DRAW1);
    pub const DRAW_THREE: Self = Self(KLONDIKE_DRAW3);

    pub const fn klondike(draw: DrawProfile) -> Self {
        match draw {
            DrawProfile::One => Self::DRAW_ONE,
            DrawProfile::Three => Self::DRAW_THREE,
        }
    }

    /// The game a deal counts as in the history: Vegas deals count as the
    /// Klondike of the same draw.
    pub fn from_game_id(id: &str) -> Option<Self> {
        match id {
            VEGAS_DRAW1 => Some(Self::DRAW_ONE),
            VEGAS_DRAW3 => Some(Self::DRAW_THREE),
            _ => Self::from_id(id),
        }
    }

    /// A built-in game named in code; `id` must be its registry id.
    pub const fn built_in(id: &'static str) -> Self {
        Self(id)
    }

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

    pub fn spec(self) -> &'static GameSpec {
        self.entry().spec()
    }

    pub fn metadata(self) -> &'static Metadata {
        self.entry().metadata()
    }

    pub fn navigation(self) -> Navigation {
        self.metadata().navigation
    }

    /// Own rules go by the name the player gave them.
    pub fn title(self) -> &'static str {
        crate::own_rules::name(self).unwrap_or(self.metadata().name)
    }

    pub fn shuffle_version(self) -> u8 {
        self.spec().shuffle_revision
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
    fn every_registered_game_is_a_spec_game_exactly_once() {
        assert_eq!(SpecGame::all().len(), registry::entries().len());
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

    #[test]
    fn storage_keys_are_unambiguous() {
        let mut keys = std::collections::HashSet::new();
        for &game in SpecGame::all() {
            assert!(keys.insert(game.id()));
            for alias in game.aliases() {
                assert!(keys.insert(alias));
                assert_eq!(SpecGame::from_key(alias), Some(game));
            }
        }
    }

    #[test]
    fn catalog_order_and_persistence_keys_stay_stable() {
        let first: Vec<_> = SpecGame::all()[..18].iter().map(|game| game.id()).collect();
        assert_eq!(
            first,
            [
                "klondike-draw1",
                "klondike-draw3",
                "freecell",
                "spider-1suit",
                "pyramid-single-pass",
                "golf-non-wrapping",
                "tripeaks-non-wrapping",
                "spider-2suit",
                "spider-4suit",
                "thoughtful",
                "whitehead",
                "easthaven",
                "yukon",
                "russian",
                "bakers",
                "eight-off",
                "seahaven-towers",
                "spiderette",
            ]
        );
        // Keys that earlier builds wrote still load.
        for (old, id) in [
            ("tripeaks", "tripeaks-non-wrapping"),
            ("spider-one", "spider-1suit"),
            ("spider-two", "spider-2suit"),
            ("spider-four", "spider-4suit"),
            ("pyramid", "pyramid-single-pass"),
        ] {
            assert_eq!(SpecGame::from_key(old).unwrap().id(), id);
        }
        assert_eq!(SpecGame::klondike(DrawProfile::One).id(), "klondike-draw1");
        assert_eq!(
            SpecGame::klondike(DrawProfile::Three).id(),
            "klondike-draw3"
        );
    }
}
