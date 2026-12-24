use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, Redeals, ZoneRole};
use crate::games::klondike::table::{equal, validated, with_cells, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("squadron", "Squadron", None);

pub fn squadron() -> Arc<GameSpec> {
    let mut opening = equal(10, 4, 4);
    opening.push(DealStep::OneEach {
        role: ZoneRole::Cell,
        face_up: true,
    });
    let table = Table {
        opening,
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::FreeCells,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    with_cells(&mut spec, 3, 1);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, squadron, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Forty Thieves with three free cells that start full.",
        layout: "Ten columns hold four open cards each, and three cells hold one card each. The other 61 cards are the stock.",
        tip: "Empty the cells before you turn many cards. They are your only way out later.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "three cells", "same suit", "no redeal"],
    navigation: Navigation::Piles,
});
