use std::sync::Arc;

use super::cell_builders::{cell, common, finish, homes, routes, ANY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("clink", "Clink", None);
pub const CLINK: &str = IDENTITY.key;

pub fn clink() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let mut spec = common(IDENTITY, 1, 8);
    spec.zones.extend((0..2).map(|i| cell(i, false)));
    spec.zones.extend(homes(2, false, 26, 3));
    spec.deal = vec![
        DealStep::RankToColourPiles {
            role: Foundation,
            rank: Rank::Ace,
        },
        DealStep::Heights {
            role: Tableau,
            heights: vec![6; 8],
            face_up_tail: 6,
        },
        DealStep::OneEach {
            role: Cell,
            face_up: true,
        },
    ];
    spec.rules = routes(
        EmptyAccepts::Any,
        false,
        Link {
            rank: RankStep::AscendingWrap,
            colour: ColourRule::Alternating,
            ..ANY
        },
        EmptyAccepts::None,
    );
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, clink, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build red-black alternation at home as well as on the tableau.",
        layout: "Eight open columns receive six cards each. Two single-card cells are filled and the homes start with one red Ace and one black Ace.",
        stock: "There is no stock or redeal.",
        tip: "A home continues from King to Ace only if the colours alternate.",
        objective: "Build two 26-card homes, each covering two ascending rank cycles with alternating colours.",
        moves: &[
            "Move any descending, alternating-colour tail. Any valid tail may fill a vacant column.",
            "A cell holds only one card; each home takes a single top card.",
            "Home ranks ascend and wrap while the next card must have the opposite colour.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["alternating homes", "two rank cycles", "two cells"],
    navigation: Navigation::Piles,
});
