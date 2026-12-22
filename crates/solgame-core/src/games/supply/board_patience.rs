use std::sync::Arc;

use super::builders::{builds, checked, game, homes, piles, suited, ANY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, DealStep, EmptyAccepts, GameSpec, Link, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("board-patience", "Board Patience", None);
pub const BOARD_PATIENCE: &str = IDENTITY.key;

pub fn board_patience() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = game(IDENTITY, 1);
    spec.stock = None;
    spec.zones.extend(homes((3..7).map(|x| (x, 0)), true));
    spec.zones
        .extend(piles(Tableau, "tableau", (0..10).map(|x| (x, 1)), None));
    spec.deal = vec![
        DealStep::FirstCardToSuitPile { role: Foundation },
        DealStep::Heights {
            role: Tableau,
            heights: [vec![6], vec![5; 9]].concat(),
            face_up_tail: 6,
        },
    ];
    spec.rules = builds(
        [Tableau, Foundation],
        Tableau,
        Link {
            rank: RankStep::AdjacentWrap,
            colour: ColourRule::Alternating,
            ..ANY
        },
        EmptyAccepts::Any,
    );
    spec.rules.extend(builds(
        [Tableau],
        Foundation,
        suited(RankStep::AscendingWrap),
        EmptyAccepts::InitialFoundationBase,
    ));
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, board_patience, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build up or down by alternating colour; all homes start on the opening rank.",
        layout: "The first card is dealt to its suited home. The first column holds six open cards; nine more hold five each.",
        stock: "All cards start on the table; there is no stock.",
        tip: "Look for moves between King and Ace in either direction.",
        objective: "Move all 52 cards to the four suited foundations.",
        moves: &[
            "Move one card to the next higher or lower rank of the opposite colour, wrapping between King and Ace.",
            "Any single playable card fills a vacancy, including from a foundation.",
            "An empty home accepts its own suit at the opening rank, even if all homes are empty. Then build up in suit, wrapping from King to Ace.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "wrapping ranks", "seeded foundation"],
    navigation: Navigation::Piles,
});
