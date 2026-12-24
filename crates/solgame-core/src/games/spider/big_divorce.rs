use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealRowRule, DealRowWidth};
use crate::engine::{GameSpec, Link, RankStep, SuitRule};
use crate::games::spider::table::{Finish, Table, ANY_SUIT, ROWS};

/// Down in rank, and a King lies on an Ace.
const ROUND: Link = Link {
    rank: RankStep::DescendingWrap,
    ..ANY_SUIT
};
const ROUND_IN_SUIT: Link = Link {
    suit: SuitRule::Same,
    ..ROUND
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-divorce", "Big Divorce", None);

pub fn big_divorce() -> Arc<GameSpec> {
    Table {
        onto: ROUND,
        run: ROUND_IN_SUIT,
        finish: Finish::Runs(ROUND_IN_SUIT),
        rows: Some(DealRowRule {
            width: DealRowWidth::OccupiedOnly,
            ..ROWS
        }),
        ..Table::spider(3, vec![(6, 1); 13])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_divorce, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Grounds for a Divorce with three decks and hidden cards.",
        layout: "Thirteen columns of six cards, only the last one open. The other 78 cards are the stock.",
        tip: "A new row skips empty columns, so a gap you make stays yours until you use it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "round the corner", "stock rows"],
    navigation: Navigation::Piles,
});
