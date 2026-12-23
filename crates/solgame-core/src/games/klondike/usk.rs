use std::sync::Arc;

use super::builders::validated;
use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, GatherOrder, GatherRule, Layout, ZoneRole, ZoneSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("usk", "Usk", None);

pub fn usk() -> Arc<GameSpec> {
    let heights = vec![8, 8, 8, 7, 6, 5, 4, 3, 2, 1];
    let mut spec = Table {
        opening: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: heights.clone(),
            face_up_tail: 8,
        }],
        ..Table::new(1, 10, Feed::Nothing)
    }
    .spec(IDENTITY);
    // Always empty: it only holds the redeal.
    spec.zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    spec.gather = Some(GatherRule {
        redeals: 1,
        heights,
        order: GatherOrder::Rows,
        cells: false,
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, usk, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Castles,
    rules: RuleText {
        summary: "Somerset with movable runs, only Kings in gaps, and one redeal.",
        layout: "All 52 cards lie open in ten columns: three of eight cards, then seven, six and so on down to one.",
        stock: "There is no stock. Once, whenever you like, you may gather the columns and deal them again. They are picked up from left to right, each from its bottom card up, and dealt without a shuffle, one row at a time, into the same shape.",
        tip: "The redeal does not shuffle, so you can work out where a card will land. Cards already on the foundations shift all that follow them.",
        objective: "Build four suited foundations from Ace to King.",
        moves: &[
            "Build columns down one rank at a time in alternating colours.",
            "Move any ordered run from one column to another.",
            "Only a King, or a run it leads, can go to an empty column.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["open", "one redeal", "no stock"],
    navigation: Navigation::Piles,
});
