//! Built-in generic specs and catalog metadata, in native catalog order.
//! These IDs belong to the rules engine, not the native storage codecs.

use std::sync::{Arc, LazyLock};

use super::{
    freecell::{freecell, FREECELL},
    golf::{golf, GOLF_NON_WRAPPING},
    klondike::{klondike, KLONDIKE_DRAW1, KLONDIKE_DRAW3},
    pyramid::{pyramid, PYRAMID},
    spider::{spider, SPIDER_1SUIT, SPIDER_2SUIT},
    GameId, GameSpec, RuleGame, SpecError,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Klondike,
    FreeCell,
    Spider,
    Pyramid,
    Golf,
}

/// Editorial catalog guidance, not a measured solvability estimate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Moderate,
    Hard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Navigation {
    Piles,
    ExposedCards,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata {
    pub name: &'static str,
    pub family: Family,
    pub rules: &'static str,
    pub difficulty: Difficulty,
    pub tags: &'static [&'static str],
    pub navigation: Navigation,
}

/// An immutable catalog entry that shares its spec with created games.
#[derive(Debug)]
pub struct Entry {
    spec: Arc<GameSpec>,
    metadata: Metadata,
}

impl Entry {
    pub fn id(&self) -> &GameId {
        &self.spec.id
    }

    pub const fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    pub fn spec(&self) -> &GameSpec {
        &self.spec
    }

    pub fn start(&self, seed: u64) -> Result<RuleGame, SpecError> {
        RuleGame::new(Arc::clone(&self.spec), seed)
    }
}

struct Definition {
    id: &'static str,
    factory: fn() -> Arc<GameSpec>,
    metadata: Metadata,
}

const DEFINITIONS: [Definition; 7] = [
    Definition {
        id: KLONDIKE_DRAW1,
        factory: || klondike(1),
        metadata: Metadata {
            name: "Klondike · Draw 1",
            family: Family::Klondike,
            rules: "Build alternating columns down and foundations up by suit. Turn one stock card at a time.",
            difficulty: Difficulty::Easy,
            tags: &["foundations", "alternating colors", "draw one"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: KLONDIKE_DRAW3,
        factory: || klondike(3),
        metadata: Metadata {
            name: "Klondike · Draw 3",
            family: Family::Klondike,
            rules: "Build four suit foundations. Turn up to three stock cards, but play only the top of the waste.",
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "alternating colors", "draw three"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FREECELL,
        factory: freecell,
        metadata: Metadata {
            name: "FreeCell",
            family: Family::FreeCell,
            rules: "Use four temporary cells and spare columns to move alternating runs. Build up all four suit foundations.",
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open information", "temporary cells"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SPIDER_1SUIT,
        factory: || spider(false),
        metadata: Metadata {
            name: "Spider · One Suit",
            family: Family::Spider,
            rules: "Clear eight descending spade runs from king to ace. Fill all columns before dealing another row.",
            difficulty: Difficulty::Moderate,
            tags: &["runs", "one suit", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: PYRAMID,
        factory: pyramid,
        metadata: Metadata {
            name: "Pyramid",
            family: Family::Pyramid,
            rules: "Remove exposed pairs that add to 13, or remove kings on their own. Clear the pyramid in one pass through the stock.",
            difficulty: Difficulty::Easy,
            tags: &["pairing", "single pass", "sum 13"],
            navigation: Navigation::ExposedCards,
        },
    },
    Definition {
        id: GOLF_NON_WRAPPING,
        factory: golf,
        metadata: Metadata {
            name: "Golf",
            family: Family::Golf,
            rules: "Clear all seven columns by playing one rank above or below the waste. Ace and king do not connect.",
            difficulty: Difficulty::Easy,
            tags: &["adjacent ranks", "single pass", "no wrapping"],
            navigation: Navigation::ExposedCards,
        },
    },
    Definition {
        id: SPIDER_2SUIT,
        factory: || spider(true),
        metadata: Metadata {
            name: "Spider · Two Suits",
            family: Family::Spider,
            rules: "Hearts and spades can build on each other, but only one-suit runs can move together and clear.",
            difficulty: Difficulty::Hard,
            tags: &["runs", "two suits", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
];

static BUILT_INS: LazyLock<[Entry; DEFINITIONS.len()]> =
    LazyLock::new(|| validate(DEFINITIONS).expect("built-in game registry must be valid"));

fn validate<const N: usize>(definitions: [Definition; N]) -> Result<[Entry; N], SpecError> {
    let mut entries: Vec<Entry> = Vec::with_capacity(N);
    for Definition {
        id,
        factory,
        metadata,
    } in definitions
    {
        let invalid = |reason| SpecError(format!("registry {id}: {reason}"));
        let spec = factory();
        spec.validate()?;
        if id.trim().is_empty() || spec.id.as_str() != id {
            return Err(invalid("factory ID disagrees with registry ID"));
        }
        if entries.iter().any(|entry| entry.id() == &spec.id) {
            return Err(invalid("duplicate game ID"));
        }
        if metadata.name.trim().is_empty()
            || metadata.rules.trim().is_empty()
            || metadata.tags.is_empty()
            || metadata.tags.iter().any(|tag| tag.trim().is_empty())
        {
            return Err(invalid("empty display metadata"));
        }
        entries.push(Entry { spec, metadata });
    }
    entries
        .try_into()
        .map_err(|_| SpecError("registry length mismatch".into()))
}

/// Enumerate the validated built-ins in display order.
pub fn entries() -> &'static [Entry] {
    &*BUILT_INS
}

/// Resolve the built-in spec for an engine game ID.
pub fn lookup(id: &GameId) -> Option<&'static Entry> {
    lookup_str(id.as_str())
}

/// Resolve a stored string exactly, without interpreting a native codec key.
pub fn lookup_str(id: &str) -> Option<&'static Entry> {
    entries().iter().find(|entry| entry.id().as_str() == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Game as _, ZoneRole};

    #[test]
    fn stable_ids_and_order_match_native_catalog() {
        let ids: Vec<_> = entries().iter().map(|entry| entry.id().as_str()).collect();
        assert_eq!(
            ids,
            [
                "klondike-draw1",
                "klondike-draw3",
                "freecell",
                "spider-1suit",
                "pyramid-single-pass",
                "golf-non-wrapping",
                "spider-2suit",
            ]
        );
        for entry in entries() {
            assert!(std::ptr::eq(lookup(entry.id()).unwrap(), entry));
            assert!(std::ptr::eq(
                lookup_str(entry.id().as_str()).unwrap(),
                entry
            ));
            assert!(!entry.spec().zones.is_empty());
        }
        assert!(lookup_str("klondike-one").is_none());
        assert!(lookup(&GameId::new("unknown")).is_none());
        assert_eq!(
            lookup_str(PYRAMID).unwrap().metadata().navigation,
            Navigation::ExposedCards
        );
        assert_eq!(
            lookup_str(GOLF_NON_WRAPPING).unwrap().metadata().navigation,
            Navigation::ExposedCards
        );
        assert_eq!(
            lookup_str(SPIDER_2SUIT).unwrap().metadata().family,
            Family::Spider
        );
    }

    #[test]
    fn every_entry_starts_the_matching_seeded_profile() {
        let direct = [
            klondike(1),
            klondike(3),
            freecell(),
            spider(false),
            pyramid(),
            golf(),
            spider(true),
        ];
        for (entry, expected) in entries().iter().zip(direct) {
            assert_eq!(entry.spec(), &*expected);
            for seed in [0, 42, u64::MAX] {
                let game = entry.start(seed).unwrap();
                assert_eq!(game.deal_id(), expected.deal_id(seed));
                assert_eq!(game, RuleGame::new(Arc::clone(&expected), seed).unwrap());
                assert_eq!(game.move_count(), 0);
                assert!(game.view().zones.iter().any(|zone| !zone.cards.is_empty()));
            }
        }
        let one = lookup_str(KLONDIKE_DRAW1).unwrap();
        let three = lookup_str(KLONDIKE_DRAW3).unwrap();
        assert_eq!(one.spec().stock.unwrap().draw, 1);
        assert_eq!(three.spec().stock.unwrap().draw, 3);
        let one = lookup_str(SPIDER_1SUIT).unwrap();
        let two = lookup_str(SPIDER_2SUIT).unwrap();
        assert_ne!(one.spec().run_suits, two.spec().run_suits);
        assert_eq!(two.spec().zones_of(ZoneRole::Tableau).len(), 10);
    }

    #[test]
    fn rejects_duplicate_ids_mismatched_factory_and_missing_metadata() {
        let make = || {
            let [_, _, free, ..] = DEFINITIONS;
            free
        };
        assert!(validate([make(), make()])
            .unwrap_err()
            .0
            .contains("duplicate"));
        let mut mismatched = make();
        mismatched.factory = golf;
        assert!(validate([mismatched]).unwrap_err().0.contains("factory ID"));
        let mut empty = make();
        empty.metadata.tags = &[" "];
        assert!(validate([empty]).unwrap_err().0.contains("metadata"));
    }
}
