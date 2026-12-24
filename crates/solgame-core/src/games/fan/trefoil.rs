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
    family: Family::Fans,
    rules: RuleText {
        summary: "Build down in suit across sixteen open fans, starting with the Aces at home.",
        layout: "Each suit starts with its Ace in the foundation. The other cards are dealt into sixteen open fans of three.",
        stock: "No cards are drawn. Twice in the game, whenever you like, use Redeal (D) to shuffle the remaining cards into fans of three. The last fan may be shorter.",
        tip: "Look for a move that uncovers the next card in a foundation. The foundations are never shuffled.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "open tableau", "aces home", "two redeals"],
    navigation: Navigation::Piles,
});
