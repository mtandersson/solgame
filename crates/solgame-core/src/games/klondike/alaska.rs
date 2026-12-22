use std::sync::Arc;

use super::russian::russian;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::{GameId, GameSpec, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("alaska", "Alaska", None);
pub const ALASKA: &str = IDENTITY.key;

/// Alaska uses the Yukon opening with bidirectional same-suit building.
pub fn alaska() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(russian());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.rules.retain(|rule| rule.from != ZoneRole::Foundation);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.onto.rank = RankStep::Adjacent;
        }
    }
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, alaska, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build one rank higher or lower in the same suit.",
        layout: "The first column holds one open card. The next six hold one through six hidden cards, with five open cards on each.",
        stock: "All 52 cards start in the tableau; there is no stock or waste.",
        tip: "Look in both directions for a move that uncovers a hidden card.",
        objective: FOUNDATIONS,
        moves: &[
            "Pick an exposed card and carry every card above it, regardless of their order or suits.",
            "The first card in the packet must be one rank higher or lower in the same suit. Ace and King do not connect.",
            "Only a King or a packet led by a King can fill an empty column. Reveal any hidden card left uncovered.",
            "Send single top cards to ascending suit foundations. Cards do not return from foundations.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations", "unordered groups", "same suit", "both directions", "no stock"],
    navigation: Navigation::Piles,
});
