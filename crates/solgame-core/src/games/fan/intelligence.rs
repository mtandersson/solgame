use std::sync::Arc;

use super::redealt::Redealt;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, GameSpec, GatherOrder, GatherRule, Link, RankStep, RefillRule, ZoneRole,
};
use crate::games::klondike::table::{equal, validated, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("intelligence", "Intelligence", None);

pub fn intelligence() -> Arc<GameSpec> {
    let rows = [
        equal(18, 3, 3),
        vec![DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        }],
    ];
    let mut spec = Redealt {
        onto: Link {
            rank: RankStep::Adjacent,
            ..SAME_SUIT
        },
        aces_home: false,
        ..Redealt::new(2, 18, 2, rows.concat())
    }
    .spec(IDENTITY);
    spec.refill = Some(RefillRule {
        count: 3,
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![3; 18],
        order: GatherOrder::Columns,
        cells: false,
        shuffled: true,
        with_stock: true,
        hidden: false,
        first: None,
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, intelligence, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "La Belle Lucie with two decks, building both up and down.",
        layout: "Eighteen fans have three open cards each. The other 50 cards are the stock.",
        stock: "The stock only fills empty columns. Twice you may redeal (D), at any time: the cards in the columns and the stock are shuffled together, eighteen columns get three cards each, and the rest is the new stock.",
        tip: "Every fan you clear brings three new cards. Clear them before you spend a redeal.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "fans", "two redeals"],
    navigation: Navigation::Piles,
});
