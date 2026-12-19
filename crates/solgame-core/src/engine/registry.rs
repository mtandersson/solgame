//! Built-in generic specs and catalog metadata, in native catalog order.
//! These IDs belong to the rules engine, not the native storage codecs.

use std::sync::{Arc, LazyLock};

use super::{
    freecell::{bakers, eight_off, freecell, seahaven, BAKERS, EIGHT_OFF, FREECELL, SEAHAVEN},
    golf::{golf, GOLF_NON_WRAPPING},
    klondike::{
        easthaven, klondike, russian, thoughtful, whitehead, yukon, EASTHAVEN, KLONDIKE_DRAW1,
        KLONDIKE_DRAW3, RUSSIAN, THOUGHTFUL, WHITEHEAD, YUKON,
    },
    pyramid::{pyramid, PYRAMID},
    spider::{
        spider, spider_with_profile, SpiderProfile, SPIDERETTE, SPIDER_1SUIT, SPIDER_2SUIT,
        SPIDER_4SUIT,
    },
    GameId, GameSpec, Redeals, RuleGame, SpecError,
};
use crate::DrawProfile;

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
    pub rules: RuleText,
    pub difficulty: Difficulty,
    pub tags: &'static [&'static str],
    pub navigation: Navigation,
}

/// Short catalog description and complete compact rules preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleText {
    pub summary: &'static str,
    pub objective: &'static str,
    pub moves: &'static [&'static str],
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

const FOUNDATIONS: &str = "Build all four suit foundations from ace through king.";
const ALTERNATE: &str = "Build columns downward in alternating colors.";
const KINGS: &str = "Only a king or a king-led run can fill an empty column.";

const DEFINITIONS: [Definition; 17] = [
    Definition {
        id: KLONDIKE_DRAW1,
        factory: || klondike(1),
        metadata: Metadata {
            name: "Klondike · Draw 1",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Turn over the stock one card at a time.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    KINGS,
                    "Draw one card and play only the top waste card.",
                    "When the stock is empty, turn the waste over to reuse it.",
                ],
            },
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
            rules: RuleText {
                summary: "Turn over three stock cards at a time and play the top one.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    KINGS,
                    "Draw up to three cards; only the top waste card is playable.",
                    "When the stock is empty, turn the waste over to reuse it.",
                ],
            },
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
            rules: RuleText {
                summary: "All cards are visible. Use four temporary cells to open up moves.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    "Each of the four free cells holds one card.",
                    "An empty column accepts any rank.",
                    "Free cells and spare columns limit how long a run can move.",
                ],
            },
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
            rules: RuleText {
                summary: "Build same-suit runs from king to ace to clear them.",
                objective: "Clear all eight complete king-to-ace runs.",
                moves: &[
                    "Build downward by rank. All cards are of one suit.",
                    "Move an exposed descending run together.",
                    "An empty column accepts any rank.",
                    "Deal a stock row only if all ten columns contain a card.",
                ],
            },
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
            rules: RuleText {
                summary: "Pair exposed cards to make 13. Remove kings alone.",
                objective: "Win by clearing all cards in the pyramid.",
                moves: &[
                    "Pair two exposed cards that add up to 13.",
                    "Remove an exposed king on its own.",
                    "The top waste card can pair with an exposed pyramid card.",
                    "Draw from the stock one card at a time; no redeal.",
                ],
            },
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
            rules: RuleText {
                summary: "Clear the columns by moving a card one rank from the waste.",
                objective: "Clear all seven columns.",
                moves: &[
                    "Move the exposed card one rank above or below the waste.",
                    "Suits do not matter. Ace and king do not wrap.",
                    "Draw one card from the stock whenever you choose.",
                    "There is no redeal or move back from the waste.",
                ],
            },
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
            rules: RuleText {
                summary: "Build runs of hearts or spades from king to ace.",
                objective: "Clear all eight complete king-to-ace runs.",
                moves: &[
                    "Build downward by rank. Hearts and spades can mix in a pile.",
                    "Only a descending run of one suit can move or be cleared.",
                    "An empty column accepts any rank.",
                    "Deal a stock row only if all ten columns contain a card.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["runs", "two suits", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SPIDER_4SUIT,
        factory: || spider_with_profile(SpiderProfile::FourSuit),
        metadata: Metadata {
            name: "Spider · Four Suits",
            family: Family::Spider,
            rules: RuleText {
                summary: "Build with all four suits and clear eight complete runs.",
                objective: "Clear all eight complete king-to-ace runs.",
                moves: &[
                    "Build downward by rank. All four suits can share a pile.",
                    "Only a descending run of one suit can move or be cleared.",
                    "An empty column accepts any rank.",
                    "Deal a stock row only if all ten columns contain a card.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["runs", "four suits", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: THOUGHTFUL,
        factory: || thoughtful(DrawProfile::Three, Redeals::Unlimited),
        metadata: Metadata {
            name: "Thoughtful",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Plan ahead with every tableau card in view.",
                objective: FOUNDATIONS,
                moves: &[
                    "All 28 tableau cards start face up; stock cards stay hidden.",
                    ALTERNATE,
                    KINGS,
                    "Draw three at a time; play the top waste card and recycle freely.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open tableau", "draw three"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: WHITEHEAD,
        factory: whitehead,
        metadata: Metadata {
            name: "Whitehead",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build with matching colours and make the most of one stock pass.",
                objective: FOUNDATIONS,
                moves: &[
                    "The opening tableau is face up. Build downward in the same colour.",
                    "Move a descending group only when every card in the group shares a suit.",
                    "Any exposed card or movable group can fill an empty column.",
                    "Draw one; only the top waste card can play. The stock cannot be recycled.",
                    "Cards cannot be taken back from the foundations.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open tableau", "same colour", "single pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: EASTHAVEN,
        factory: easthaven,
        metadata: Metadata {
            name: "Easthaven",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build alternating runs as the stock covers the board in rows.",
                objective: FOUNDATIONS,
                moves: &[
                    "Each column starts with two cards down and one up.",
                    "Build downward in alternating colours; a valid run moves together.",
                    "Only Kings or King-led runs may move into a vacancy.",
                    "Stock deals face up left to right, even into vacancies. The last row has three cards.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["foundations", "stock rows", "single pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: YUKON,
        factory: yukon,
        metadata: Metadata {
            name: "Yukon",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Move whole groups of exposed cards without putting them in order first.",
                objective: FOUNDATIONS,
                moves: &[
                    "The entire deck is on the tableau; there is no stock or waste.",
                    "Lift any face-up card together with every card lying on it.",
                    "Only the lead card must fit: one rank lower and the opposite colour.",
                    "Only a King can lead a move into an empty column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "unordered groups", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: RUSSIAN,
        factory: russian,
        metadata: Metadata {
            name: "Russian Solitaire",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Carry exposed groups together and build down within a suit.",
                objective: FOUNDATIONS,
                moves: &[
                    "All cards start on the tableau. There is no stock or waste.",
                    "Lift a face-up card with all cards above it, as they are.",
                    "The lead card lands one rank lower, in the same suit.",
                    "Only Kings or King-led groups can fill empty columns.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["foundations", "unordered groups", "same suit", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BAKERS,
        factory: bakers,
        metadata: Metadata {
            name: "Baker’s Game",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build same-suit runs and use four cells to make room.",
                objective: FOUNDATIONS,
                moves: &[
                    "All cards start face up across eight columns.",
                    "Build downward within one suit; any rank can fill a vacancy.",
                    "Each free cell holds just one card.",
                    "Empty cells and spare columns limit how many cards can move together.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["free cells", "foundations", "same suit"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: EIGHT_OFF,
        factory: eight_off,
        metadata: Metadata {
            name: "Eight Off",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Use eight cells and play one card at a time.",
                objective: FOUNDATIONS,
                moves: &[
                    "Eight columns hold six face-up cards each.",
                    "The first four cells start filled; the other four are free.",
                    "Move one card at a time, building down in the same suit.",
                    "Only Kings can fill an empty column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["free cells", "foundations", "same suit", "single card"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SEAHAVEN,
        factory: seahaven,
        metadata: Metadata {
            name: "Seahaven Towers",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build within each suit across ten columns, with four reserve cells.",
                objective: FOUNDATIONS,
                moves: &[
                    "Ten columns start with five face-up cards apiece.",
                    "The first two of four reserve cells start occupied.",
                    "Play one card at a time; build columns downward in the same suit.",
                    "An empty column accepts only a King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["free cells", "foundations", "same suit", "single card"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SPIDERETTE,
        factory: || spider_with_profile(SpiderProfile::Spiderette),
        metadata: Metadata {
            name: "Spiderette",
            family: Family::Spider,
            rules: RuleText {
                summary: "Clear four suited runs on a seven-column, one-deck board.",
                objective: "Clear four suited King-to-Ace runs.",
                moves: &[
                    "Build downward by rank. Move a group only if it is face up and all one suit.",
                    "Any movable card or run may fill a gap. All columns must be filled to deal.",
                    "Deal three rows of seven, then the last three cards onto the leftmost columns.",
                    "Full suited sequences are cleared automatically.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["runs", "same suit", "stock rows", "one deck"],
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
            || metadata.rules.summary.trim().is_empty()
            || metadata.rules.objective.trim().is_empty()
            || metadata.rules.moves.is_empty()
            || metadata
                .rules
                .moves
                .iter()
                .any(|rule| rule.trim().is_empty())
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
            spider_with_profile(SpiderProfile::FourSuit),
            thoughtful(DrawProfile::Three, Redeals::Unlimited),
            whitehead(),
            easthaven(),
            yukon(),
            russian(),
            bakers(),
            eight_off(),
            seahaven(),
            spider_with_profile(SpiderProfile::Spiderette),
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
