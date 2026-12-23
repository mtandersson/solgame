use std::sync::Arc;

use super::cell_builders::{cell, common, finish, homes, routes, UP_SUITED};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new(
    "double-freecell-traditional",
    "Double FreeCell (Traditional)",
    None,
);
pub const DOUBLE_FREECELL_TRADITIONAL: &str = IDENTITY.key;

pub fn double_freecell_traditional() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = common(IDENTITY, 2, 10);
    for zone in &mut spec.zones {
        zone.grid.1 = 2;
    }
    spec.zones.extend((0..8).map(|i| {
        let mut zone = cell(i, false);
        zone.grid.1 = 1;
        zone
    }));
    spec.zones.extend(homes(8, true, 13, 0));
    spec.deal = vec![DealStep::RoundRobin {
        role: Tableau,
        face_up: true,
    }];
    spec.rules = routes(
        EmptyAccepts::Any,
        false,
        UP_SUITED,
        EmptyAccepts::Rank(Rank::Ace),
    );
    for rule in &mut spec.rules {
        if rule.from == Tableau && rule.to == Tableau {
            rule.max_run = MaxRun::FreeCells;
        }
    }
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_freecell_traditional, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 225 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Play FreeCell with two decks, eight cells and two homes per suit.",
        layout: "Deal eleven cards to each of the first four columns and ten to each of the other six. Every card is face up. The eight cells and eight foundations start empty.",
        tip: "Leave cells open to carry longer alternating runs.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "open information", "eight cells"],
    navigation: Navigation::Piles,
});
