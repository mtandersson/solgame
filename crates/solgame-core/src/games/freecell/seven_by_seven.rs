use std::sync::Arc;

use super::cell_builders::finish;
use super::table::{columns_then_cells, Table, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    GameSpec, GatherOrder, GatherRule, Layout, Link, RankStep, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("seven-by-seven", "Seven by Seven", None);

pub fn seven_by_seven() -> Arc<GameSpec> {
    let mut spec = Table {
        deal: columns_then_cells(vec![7; 7]),
        build: Link {
            rank: RankStep::Adjacent,
            ..SAME_SUIT
        },
        ..Table::new(1, 7, 3)
    }
    .spec(IDENTITY);
    // A card gains nothing by changing cells.
    spec.rules
        .retain(|rule| (rule.from, rule.to) != (ZoneRole::Cell, ZoneRole::Cell));
    // Always empty: it only holds the redeals.
    spec.zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (8, 0),
    ));
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![7; 7],
        order: GatherOrder::Rows,
        cells: true,
    });
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, seven_by_seven, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Three cells that start full, runs in suit both ways, and two redeals.",
        layout: "Seven open columns hold seven cards each. The last three cards start in the three cells.",
        stock: "There is no stock. Twice, whenever you like, you may gather the cards and deal them again: first those in the cells, then the columns from left to right, each from its bottom card up. They are dealt without a shuffle, one row at a time, with the last cards in the cells.",
        tip: "Save the redeals until you are really stuck. They break up the runs you have built, but bring the bottom cards of the columns into new places.",
        objective: "Build four suited foundations from Ace to King.",
        moves: &[
            "Build columns up or down one rank at a time in the same suit, and change direction as you like. King and Ace are not neighbours.",
            "Move one card at a time, or a run as long as the empty cells and columns could carry card by card.",
            "An empty column takes any card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["same suit", "up and down", "three cells", "two redeals"],
    navigation: Navigation::Piles,
});
