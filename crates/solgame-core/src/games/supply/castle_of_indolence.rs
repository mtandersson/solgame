use std::sync::Arc;

use super::builders::{builds, checked, game, homes, piles, ANY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, RankStep, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("castle-of-indolence", "Castle of Indolence", None);
pub const CASTLE_OF_INDOLENCE: &str = IDENTITY.key;

pub fn castle_of_indolence() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau};
    let mut spec = game(IDENTITY, 2);
    spec.stock = None;
    spec.zones.extend(homes((0..8).map(|x| (x, 0)), false));
    spec.zones
        .extend(piles(Reserve, "reserve", (0..4).map(|x| (x, 1)), None));
    spec.zones
        .extend(piles(Tableau, "tableau", (0..8).map(|x| (x, 2)), None));
    spec.deal = vec![
        DealStep::Heights {
            role: Reserve,
            heights: vec![13; 4],
            face_up_tail: 13,
        },
        DealStep::Heights {
            role: Tableau,
            heights: vec![7, 7, 7, 7, 6, 6, 6, 6],
            face_up_tail: 7,
        },
    ];
    spec.rules = builds(
        [Tableau, Reserve],
        Tableau,
        Link {
            rank: RankStep::Descending,
            ..ANY
        },
        EmptyAccepts::Any,
    );
    spec.rules.extend(builds(
        [Tableau, Reserve],
        Foundation,
        Link {
            rank: RankStep::Ascending,
            ..ANY
        },
        EmptyAccepts::Rank(Rank::Ace),
    ));
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, castle_of_indolence, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Build down by rank and work through four reserves.",
        layout: "Eight open columns of seven, seven, seven, seven, six, six, six and six cards. Four open reserves hold thirteen cards each.",
        stock: "There is no stock or redeal.",
        tip: "Play an exposed reserve card to uncover the next one.",
        objective: "Move all 104 cards to the eight Ace-to-King foundations.",
        moves: &[
            "Move a top column or reserve card onto the next higher rank in any suit, or to a vacant column.",
            "Play only the top card of a reserve. No card may return to a reserve.",
            "Any Ace starts a home. Build up by rank without regard to suit. Foundation cards stay where they are.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundation building", "single cards"],
    navigation: Navigation::Piles,
});
