//! Presentation identity and capability metadata. Persistence codecs own their
//! wire IDs; this mapping does not use Rust enum discriminants.
pub use registry::Navigation;
use solgame_app::{resume::Profile, spec_game::SpecGame, spider_game::SpiderProfile};
use solgame_core::{
    engine::{
        freecell::{BAKERS, EIGHT_OFF, FREECELL, SEAHAVEN},
        klondike::{
            EASTHAVEN, KLONDIKE_DRAW1, KLONDIKE_DRAW3, RUSSIAN, THOUGHTFUL, WHITEHEAD, YUKON,
        },
        pyramid::PYRAMID,
        registry::{self, Metadata},
        spider::{SPIDERETTE, SPIDER_1SUIT, SPIDER_2SUIT, SPIDER_4SUIT},
    },
    DrawProfile,
};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    DrawOne,
    DrawThree,
    FreeCell,
    SpiderOneSuit,
    Pyramid,
    SpiderTwoSuit,
    SpiderFourSuit,
    Thoughtful,
    Whitehead,
    Easthaven,
    Yukon,
    Russian,
    Bakers,
    EightOff,
    Seahaven,
    Spiderette,
    /// A game played only through the shared engine; see [`SpecGame`].
    Spec(SpecGame),
}

/// Every catalog entry: native games, then spec games in registry order.
pub static VARIANTS: LazyLock<Vec<Variant>> = LazyLock::new(|| {
    NATIVE
        .into_iter()
        .chain(SpecGame::all().iter().copied().map(Variant::Spec))
        .collect()
});

const NATIVE: [Variant; 16] = [
    Variant::DrawOne,
    Variant::DrawThree,
    Variant::FreeCell,
    Variant::SpiderOneSuit,
    Variant::Pyramid,
    Variant::SpiderTwoSuit,
    Variant::SpiderFourSuit,
    Variant::Thoughtful,
    Variant::Whitehead,
    Variant::Easthaven,
    Variant::Yukon,
    Variant::Russian,
    Variant::Bakers,
    Variant::EightOff,
    Variant::Seahaven,
    Variant::Spiderette,
];

impl Variant {
    const fn registry_key(self) -> &'static str {
        match self {
            Self::DrawOne => KLONDIKE_DRAW1,
            Self::DrawThree => KLONDIKE_DRAW3,
            Self::FreeCell => FREECELL,
            Self::SpiderOneSuit => SPIDER_1SUIT,
            Self::Pyramid => PYRAMID,
            Self::SpiderTwoSuit => SPIDER_2SUIT,
            Self::SpiderFourSuit => SPIDER_4SUIT,
            Self::Thoughtful => THOUGHTFUL,
            Self::Whitehead => WHITEHEAD,
            Self::Easthaven => EASTHAVEN,
            Self::Yukon => YUKON,
            Self::Russian => RUSSIAN,
            Self::Bakers => BAKERS,
            Self::EightOff => EIGHT_OFF,
            Self::Seahaven => SEAHAVEN,
            Self::Spiderette => SPIDERETTE,
            Self::Spec(game) => game.id(),
        }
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

    pub fn title(self) -> &'static str {
        self.metadata().name
    }

    pub fn details(self) -> &'static str {
        self.metadata().rules.summary
    }

    pub const fn favorite_key(self) -> &'static str {
        match self {
            Self::DrawOne => "klondike-one",
            Self::DrawThree => "klondike-three",
            Self::FreeCell => "freecell",
            Self::SpiderOneSuit => "spider-one",
            Self::SpiderTwoSuit => "spider-two",
            Self::SpiderFourSuit => "spider-four",
            Self::Thoughtful => "thoughtful",
            Self::Whitehead => "whitehead",
            Self::Easthaven => "easthaven",
            Self::Yukon => "yukon",
            Self::Russian => "russian",
            Self::Bakers => "bakers",
            Self::EightOff => "eight-off",
            Self::Seahaven => "seahaven-towers",
            Self::Spiderette => "spiderette",
            Self::Pyramid => "pyramid",
            Self::Spec(game) => game.id(),
        }
    }

    /// The catalog entry stored under `key` in favourites and recents.
    pub fn from_favorite_key(key: &str) -> Option<Self> {
        NATIVE
            .into_iter()
            .find(|variant| variant.favorite_key() == key)
            .or_else(|| SpecGame::from_key(key).map(Self::Spec))
    }

    pub const fn checkpoint_profile(self) -> Option<Profile> {
        match self {
            Self::DrawOne => Some(Profile::Klondike(DrawProfile::One)),
            Self::DrawThree => Some(Profile::Klondike(DrawProfile::Three)),
            Self::FreeCell => Some(Profile::FreeCell),
            Self::SpiderOneSuit => Some(Profile::SpiderOne),
            Self::SpiderTwoSuit => Some(Profile::SpiderTwo),
            Self::SpiderFourSuit => Some(Profile::SpiderFour),
            Self::Thoughtful => Some(Profile::Thoughtful),
            Self::Whitehead => Some(Profile::Whitehead),
            Self::Easthaven => Some(Profile::Easthaven),
            Self::Yukon => Some(Profile::Yukon),
            Self::Russian => Some(Profile::Russian),
            Self::Bakers => Some(Profile::Bakers),
            Self::EightOff => Some(Profile::EightOff),
            Self::Seahaven => Some(Profile::Seahaven),
            Self::Spiderette => Some(Profile::Spiderette),
            Self::Pyramid => Some(Profile::PyramidSinglePass),
            Self::Spec(game) => Some(Profile::Spec(game)),
        }
    }

    pub const fn history_variant(self) -> solgame_app::history::Variant {
        use solgame_app::history::Variant as Native;
        match self {
            Self::DrawOne => Native::KlondikeDrawOne,
            Self::DrawThree => Native::KlondikeDrawThree,
            Self::FreeCell => Native::FreeCell,
            Self::SpiderOneSuit => Native::SpiderOne,
            Self::Pyramid => Native::PyramidSinglePass,
            Self::SpiderTwoSuit => Native::SpiderTwo,
            Self::SpiderFourSuit => Native::SpiderFour,
            Self::Thoughtful => Native::Thoughtful,
            Self::Whitehead => Native::Whitehead,
            Self::Easthaven => Native::Easthaven,
            Self::Yukon => Native::Yukon,
            Self::Russian => Native::Russian,
            Self::Bakers => Native::Bakers,
            Self::EightOff => Native::EightOff,
            Self::Seahaven => Native::Seahaven,
            Self::Spiderette => Native::Spiderette,
            Self::Spec(game) => Native::Spec(game),
        }
    }

    pub const fn from_klondike_game(game: &solgame_app::klondike_game::KlondikeGame) -> Self {
        use solgame_core::KlondikeLayout;
        match game.layout() {
            KlondikeLayout::Yukon => Self::Yukon,
            KlondikeLayout::Russian => Self::Russian,
            KlondikeLayout::Easthaven => Self::Easthaven,
            KlondikeLayout::Whitehead => Self::Whitehead,
            KlondikeLayout::Thoughtful => Self::Thoughtful,
            KlondikeLayout::Classic => Self::from_klondike(game.draw_profile()),
        }
    }

    pub const fn from_klondike(profile: DrawProfile) -> Self {
        match profile {
            DrawProfile::One => Self::DrawOne,
            DrawProfile::Three => Self::DrawThree,
        }
    }

    pub const fn from_freecell(profile: solgame_core::freecell::Profile) -> Self {
        match profile {
            solgame_core::freecell::Profile::Classic => Self::FreeCell,
            solgame_core::freecell::Profile::Bakers => Self::Bakers,
            solgame_core::freecell::Profile::EightOff => Self::EightOff,
            solgame_core::freecell::Profile::Seahaven => Self::Seahaven,
        }
    }

    pub const fn from_spider(profile: SpiderProfile) -> Self {
        match profile {
            SpiderProfile::OneSuit => Self::SpiderOneSuit,
            SpiderProfile::TwoSuit => Self::SpiderTwoSuit,
            SpiderProfile::FourSuit => Self::SpiderFourSuit,
            SpiderProfile::Spiderette => Self::Spiderette,
        }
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
    fn native_catalog_retains_its_order_and_explicit_registry_mapping() {
        let expected = [
            ("klondike-draw1", "Klondike · Draw 1", Navigation::Piles),
            ("klondike-draw3", "Klondike · Draw 3", Navigation::Piles),
            ("freecell", "FreeCell", Navigation::Piles),
            ("spider-1suit", "Spider · One Suit", Navigation::Piles),
            ("pyramid-single-pass", "Pyramid", Navigation::ExposedCards),
            ("spider-2suit", "Spider · Two Suits", Navigation::Piles),
            ("spider-4suit", "Spider · Four Suits", Navigation::Piles),
            ("thoughtful", "Thoughtful", Navigation::Piles),
            ("whitehead", "Whitehead", Navigation::Piles),
            ("easthaven", "Easthaven", Navigation::Piles),
            ("yukon", "Yukon", Navigation::Piles),
            ("russian", "Russian Solitaire", Navigation::Piles),
            ("bakers", "Baker’s Game", Navigation::Piles),
            ("eight-off", "Eight Off", Navigation::Piles),
            ("seahaven-towers", "Seahaven Towers", Navigation::Piles),
            ("spiderette", "Spiderette", Navigation::Piles),
        ];
        let natives: Vec<_> = VARIANTS[..expected.len()]
            .iter()
            .map(|v| (v.registry_key(), v.title(), v.navigation()))
            .collect();
        assert_eq!(natives, expected);
        // Spec games follow in registry order, keyed and titled by the registry.
        let specs: Vec<_> = VARIANTS[expected.len()..].to_vec();
        let registry: Vec<_> = SpecGame::all().iter().copied().map(Variant::Spec).collect();
        assert_eq!(specs, registry);
        for variant in specs {
            let Variant::Spec(game) = variant else {
                unreachable!()
            };
            assert_eq!(variant.registry_key(), game.id());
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
            if let Variant::Spec(spec) = game {
                for alias in spec.aliases() {
                    assert!(favorites.insert(alias));
                    assert_eq!(Variant::from_favorite_key(alias), Some(game));
                }
            }
        }
        assert_eq!(ids.len(), registry::entries().len());
    }

    #[test]
    fn catalog_order_and_persistence_keys_stay_stable() {
        assert_eq!(
            VARIANTS[..16]
                .iter()
                .map(|v| v.favorite_key())
                .collect::<Vec<_>>(),
            [
                "klondike-one",
                "klondike-three",
                "freecell",
                "spider-one",
                "pyramid",
                "spider-two",
                "spider-four",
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
            VARIANTS[..16]
                .iter()
                .map(|v| v.checkpoint_profile())
                .collect::<Vec<_>>(),
            [
                Some(Profile::Klondike(DrawProfile::One)),
                Some(Profile::Klondike(DrawProfile::Three)),
                Some(Profile::FreeCell),
                Some(Profile::SpiderOne),
                Some(Profile::PyramidSinglePass),
                Some(Profile::SpiderTwo),
                Some(Profile::SpiderFour),
                Some(Profile::Thoughtful),
                Some(Profile::Whitehead),
                Some(Profile::Easthaven),
                Some(Profile::Yukon),
                Some(Profile::Russian),
                Some(Profile::Bakers),
                Some(Profile::EightOff),
                Some(Profile::Seahaven),
                Some(Profile::Spiderette),
            ]
        );
        // Favourites and recents written under TriPeaks' earlier key still load.
        assert_eq!(
            Variant::from_favorite_key("tripeaks"),
            SpecGame::from_id("tripeaks-non-wrapping").map(Variant::Spec)
        );
        // A spec game's registry id is its persisted key everywhere.
        for &variant in &VARIANTS[17..] {
            assert_eq!(
                Variant::from_favorite_key(variant.favorite_key()),
                Some(variant)
            );
            let Variant::Spec(game) = variant else {
                unreachable!()
            };
            assert_eq!(variant.favorite_key(), game.id());
            assert_eq!(variant.checkpoint_profile(), Some(Profile::Spec(game)));
        }
        for draw in [DrawProfile::One, DrawProfile::Three] {
            assert_eq!(
                Variant::from_klondike(draw).checkpoint_profile(),
                Some(Profile::Klondike(draw))
            );
        }
    }
}
