//! Presentation identity and capability metadata. Persistence codecs own their
//! wire IDs; this mapping does not use Rust enum discriminants.
pub use registry::Navigation;
use solgame_app::{resume::Profile, spec_game::SpecGame};
use solgame_core::{
    engine::{
        klondike::{KLONDIKE_DRAW1, KLONDIKE_DRAW3},
        registry::{self, Metadata},
    },
    DrawProfile,
};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// A game played through the shared engine; see [`SpecGame`].
    Spec(SpecGame),
}

/// Every catalog entry, in registry order.
pub static VARIANTS: LazyLock<Vec<Variant>> =
    LazyLock::new(|| SpecGame::all().iter().copied().map(Variant::Spec).collect());

impl Variant {
    pub const DRAW_ONE: Self = Self::Spec(SpecGame::built_in(KLONDIKE_DRAW1));
    pub const DRAW_THREE: Self = Self::Spec(SpecGame::built_in(KLONDIKE_DRAW3));

    const fn registry_key(self) -> &'static str {
        let Self::Spec(game) = self;
        game.id()
    }

    pub fn spec(self) -> &'static solgame_core::engine::GameSpec {
        registry::lookup_str(self.registry_key())
            .expect("every native variant has a built-in registry entry")
            .spec()
    }

    pub fn metadata(self) -> &'static Metadata {
        registry::lookup_str(self.registry_key())
            .expect("every native variant has a built-in registry entry")
            .metadata()
    }

    /// Own rules go by the name the player gave them.
    pub fn title(self) -> &'static str {
        let Self::Spec(game) = self;
        game.title()
    }

    pub fn from_registry_id(id: &str) -> Option<Self> {
        SpecGame::from_id(id).map(Self::Spec)
    }

    pub fn details(self) -> &'static str {
        self.metadata().rules.summary
    }

    pub const fn favorite_key(self) -> &'static str {
        self.registry_key()
    }

    /// The catalog entry stored under `key` in favourites and recents.
    pub fn from_favorite_key(key: &str) -> Option<Self> {
        SpecGame::from_key(key).map(Self::Spec)
    }

    pub const fn checkpoint_profile(self) -> Option<Profile> {
        let Self::Spec(game) = self;
        Some(Profile::Spec(game))
    }

    pub const fn history_variant(self) -> solgame_app::history::Variant {
        let Self::Spec(game) = self;
        solgame_app::history::Variant::Spec(game)
    }

    pub const fn from_klondike(profile: DrawProfile) -> Self {
        match profile {
            DrawProfile::One => Self::DRAW_ONE,
            DrawProfile::Three => Self::DRAW_THREE,
        }
    }

    /// The catalog identity of a game in history.
    pub fn from_history(variant: solgame_app::history::Variant) -> Option<Self> {
        let solgame_app::history::Variant::Spec(game) = variant;
        Some(Self::Spec(game))
    }

    pub fn navigation(self) -> Navigation {
        self.metadata().navigation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_klondike_games_are_selectable_by_stable_keys() {
        for key in [
            "thumb-and-pouch",
            "blind-alleys",
            "eastcliff",
            "big-harp",
            "aunt-mary",
        ] {
            let Some(Variant::Spec(game)) = Variant::from_favorite_key(key) else {
                panic!("{key} must resolve to a shared-engine game");
            };
            assert_eq!(game.id(), key);
            assert!(VARIANTS.contains(&Variant::Spec(game)), "{key}");
        }
    }

    #[test]
    fn ten_column_games_have_distinct_play_rules() {
        use solgame_core::engine::ZoneRole;
        let mut seen = Vec::new();
        for &variant in VARIANTS.iter() {
            let game = variant.spec();
            if game.zones_of(ZoneRole::Tableau).len() != 10
                || game.first_of(ZoneRole::Foundation).is_none()
            {
                continue;
            }
            // Ignore display identity, version numbers and opening heights.
            let rules = (
                &game.rules,
                game.stock,
                game.deal_row,
                game.refill,
                game.zones_of(ZoneRole::Cell).len(),
                game.decks,
                &game.run_suits,
            );
            for (name, previous) in &seen {
                assert_ne!(&rules, previous, "{} duplicates {name}", variant.title());
            }
            seen.push((variant.title(), rules));
        }
        assert!(seen.len() >= 41);
    }

    #[test]
    fn the_catalog_is_the_registry() {
        // The catalog is the registry, entry for entry; spec games take their
        // keys and titles from it.
        assert_eq!(VARIANTS.len(), registry::entries().len());
        for (variant, entry) in VARIANTS.iter().zip(registry::entries()) {
            assert_eq!(variant.registry_key(), entry.id().as_str());
            let Variant::Spec(game) = variant;
            assert_eq!(variant.title(), game.title());
        }
    }

    #[test]
    fn new_spider_games_are_selectable_by_stable_keys() {
        for key in [
            "black-widow",
            "tarantula",
            "relaxed-spider",
            "will-o-the-wisp",
            "grounds-for-a-divorce",
        ] {
            let Some(Variant::Spec(game)) = Variant::from_favorite_key(key) else {
                panic!("{key} must resolve to a shared-engine game");
            };
            assert_eq!(game.id(), key);
            assert!(VARIANTS.contains(&Variant::Spec(game)), "{key}");
        }
    }

    #[test]
    fn new_castle_games_are_selectable_by_stable_keys() {
        for key in [
            "beleaguered-castle",
            "citadel",
            "chessboard",
            "castles-in-spain",
            "stronghold",
        ] {
            let Some(Variant::Spec(game)) = Variant::from_favorite_key(key) else {
                panic!("{key} must resolve to a shared-engine game");
            };
            assert_eq!(game.id(), key);
            assert!(VARIANTS.contains(&Variant::Spec(game)), "{key}");
        }
    }

    #[test]
    fn catalog_storage_domains_are_unambiguous() {
        let mut ids = std::collections::HashSet::new();
        let mut favorites = std::collections::HashSet::new();
        let mut profiles = Vec::new();
        for &game in VARIANTS.iter() {
            assert!(ids.insert(game.registry_key()));
            assert!(favorites.insert(game.favorite_key()));
            assert_eq!(Variant::from_favorite_key(game.favorite_key()), Some(game));
            let profile = game.checkpoint_profile().unwrap();
            assert!(!profiles.contains(&profile));
            profiles.push(profile);
            let Variant::Spec(spec) = game;
            for alias in spec.aliases() {
                assert!(favorites.insert(alias));
                assert_eq!(Variant::from_favorite_key(alias), Some(game));
            }
        }
        assert_eq!(ids.len(), registry::entries().len());
    }

    #[test]
    fn catalog_order_and_persistence_keys_stay_stable() {
        let spec = |id| SpecGame::from_id(id).map(Profile::Spec);
        assert_eq!(
            VARIANTS[..18]
                .iter()
                .map(|v| v.favorite_key())
                .collect::<Vec<_>>(),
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
        assert_eq!(
            VARIANTS[..18]
                .iter()
                .map(|v| v.checkpoint_profile())
                .collect::<Vec<_>>(),
            [
                spec("klondike-draw1"),
                spec("klondike-draw3"),
                spec("freecell"),
                spec("spider-1suit"),
                spec("pyramid-single-pass"),
                spec("golf-non-wrapping"),
                spec("tripeaks-non-wrapping"),
                spec("spider-2suit"),
                spec("spider-4suit"),
                spec("thoughtful"),
                spec("whitehead"),
                spec("easthaven"),
                spec("yukon"),
                spec("russian"),
                spec("bakers"),
                spec("eight-off"),
                spec("seahaven-towers"),
                spec("spiderette"),
            ]
        );
        // Favourites and recents written under TriPeaks' earlier key still load.
        assert_eq!(
            Variant::from_favorite_key("tripeaks"),
            SpecGame::from_id("tripeaks-non-wrapping").map(Variant::Spec)
        );
        // So do the keys of the former Spider table.
        for (old, id) in [
            ("spider-one", "spider-1suit"),
            ("spider-two", "spider-2suit"),
            ("spider-four", "spider-4suit"),
        ] {
            assert_eq!(
                Variant::from_favorite_key(old),
                SpecGame::from_id(id).map(Variant::Spec)
            );
        }
        // Keys Pyramid was stored under while it had its own table still load.
        assert_eq!(
            Variant::from_favorite_key("pyramid"),
            SpecGame::from_id("pyramid-single-pass").map(Variant::Spec)
        );
        // A spec game's registry id is its persisted key everywhere.
        for &variant in VARIANTS.iter() {
            assert_eq!(
                Variant::from_favorite_key(variant.favorite_key()),
                Some(variant)
            );
            let Variant::Spec(game) = variant;
            assert_eq!(variant.favorite_key(), game.id());
            assert_eq!(variant.checkpoint_profile(), Some(Profile::Spec(game)));
        }
        for (draw, id) in [
            (DrawProfile::One, "klondike-draw1"),
            (DrawProfile::Three, "klondike-draw3"),
        ] {
            assert_eq!(Variant::from_klondike(draw).favorite_key(), id);
        }
    }
}
