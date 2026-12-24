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

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("very-big-divorce", "Very Big Divorce", None);

pub fn very_big_divorce() -> Arc<GameSpec> {
    Table {
        onto: ROUND,
        run: ROUND_IN_SUIT,
        finish: Finish::Runs(ROUND_IN_SUIT),
        rows: Some(DealRowRule {
            width: DealRowWidth::OccupiedOnly,
            ..ROWS
        }),
        ..Table::spider(4, vec![(6, 1); 12])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, very_big_divorce, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Grounds for a Divorce with four decks on twelve columns.",
        layout: "Twelve columns of six cards, only the last one open. The other 136 cards are the stock.",
        tip: "Empty columns make the stock last longer, for each row then takes fewer cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "round the corner", "stock rows"],
    navigation: Navigation::Piles,
});
