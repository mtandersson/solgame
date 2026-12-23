use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;
use crate::freecell::Profile;
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("king-cell", "KingCell", None);
pub const KING_CELL: &str = IDENTITY.key;

pub fn king_cell() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let mut game = build(Profile::Classic, IDENTITY);
    let spec = Arc::make_mut(&mut game);
    for rule in spec.rules.iter_mut().filter(|r| r.to == Tableau) {
        rule.onto.colour = ColourRule::Any;
        rule.run.colour = ColourRule::Any;
        rule.empty = EmptyAccepts::Rank(Rank::King);
        if rule.from == Tableau {
            rule.max_run = MaxRun::FreeCellsOnly;
        }
    }
    let takebacks = [Tableau, Cell].map(|to| {
        let template = spec
            .rules
            .iter()
            .find(|r| r.from == Tableau && r.to == to)
            .expect("FreeCell route");
        MoveRule {
            from: Foundation,
            max_run: MaxRun::One,
            ..*template
        }
    });
    let cell_to_cell = MoveRule {
        from: Cell,
        ..takebacks[1]
    };
    spec.rules.extend(takebacks);
    spec.rules.push(cell_to_cell);
    spec.validate().expect("valid KingCell");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, king_cell, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down regardless of suit and colour, keeping cells free for longer runs.",
        layout: "Eight exposed columns hold 7, 7, 7, 7, 6, 6, 6 and 6 cards. Four cells and four homes start empty.",
        tip: "Keep cells empty when you need to move several cards together.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["packed runs", "foundation building"],
    navigation: Navigation::Piles,
});
