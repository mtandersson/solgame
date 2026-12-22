use std::sync::Arc;

use super::builders::{build_fan, FanHomes, FanOpening, FanRules};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trefoil", "Trefoil", None);
pub const TREFOIL: &str = IDENTITY.key;

pub fn trefoil() -> Arc<GameSpec> {
    build_fan(
        IDENTITY,
        FanRules {
            rank: RankStep::Descending,
            suit: SuitRule::Same,
            empty: EmptyAccepts::None,
            capacity: None,
            opening_bottom: None,
            redeal: Some(DealStep::ShuffledFans {
                batch: 3,
                redeals: 2,
                one_buried_draw: false,
            }),
            opening: FanOpening::AcesHome,
            homes: FanHomes::Suited,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, trefoil, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(8)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Build down in suit across sixteen open fans, starting with the Aces at home.",
        layout: "Each suit starts with its Ace in the foundation. The other cards are dealt into sixteen open fans of three.",
        stock: "No cards are drawn. When no move remains, use Redeal (D) to shuffle and lay out the remaining fan cards, up to twice.",
        tip: "Look for a move that uncovers the next card in a foundation. The foundations are never shuffled.",
        objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
        moves: &[
            "Move a single top card onto a card exactly one rank higher of the same suit.",
            "A vacant fan cannot be filled by a move.",
            "A redeal rebuilds the fans in batches of three, with a shorter final fan when needed.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "open tableau", "aces home", "two redeals"],
    navigation: Navigation::Piles,
});
