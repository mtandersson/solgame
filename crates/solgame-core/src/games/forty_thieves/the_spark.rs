use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Link, MaxRun, RankStep, ZoneRole};
use crate::games::klondike::table::{equal, validated, Feed, Table, SAME_SUIT};
use crate::Rank;

const UP: Link = Link {
    rank: RankStep::Ascending,
    ..SAME_SUIT
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("the-spark", "The Spark", None);

pub fn the_spark() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(12, 1, 1),
        onto: UP,
        run: UP,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        base: Rank::King,
        ..Table::new(2, 12, Feed::Wastes(2))
    }
    .spec(IDENTITY);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto.rank = RankStep::Descending;
        }
    }
    if let Some(row) = &mut spec.deal_row {
        row.per_pile = 3;
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, the_spark, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Foundations go down from the King while the columns build up.",
        layout: "Twelve columns hold one open card each. The other 92 cards are the stock.",
        tip: "Everything runs the other way here: get the Kings out first and leave low cards where they are.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "two wastes", "foundations down", "no redeal"],
    navigation: Navigation::Piles,
});
