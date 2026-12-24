use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Link, RankStep, SuitRule};
use crate::games::spider::table::{Finish, Table, ANY_SUIT};

/// Down in rank, and a King lies on an Ace.
const ROUND: Link = Link {
    rank: RankStep::DescendingWrap,
    ..ANY_SUIT
};
const ROUND_IN_SUIT: Link = Link {
    suit: SuitRule::Same,
    ..ROUND
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-york", "Big York", None);

pub fn big_york() -> Arc<GameSpec> {
    Table {
        onto: ROUND,
        run: ROUND_IN_SUIT,
        finish: Finish::Runs(ROUND_IN_SUIT),
        ..Table::spider(
            3,
            [vec![(12, 12)], vec![(11, 11); 12], vec![(12, 12)]].concat(),
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_york, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "York with three decks on fourteen columns.",
        layout: "Three decks, all open. The first and the last column hold twelve cards, the twelve between them eleven.",
        tip: "Clear a short column early. With no stock, every gap you win is yours to keep.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "three decks", "round the corner"],
    navigation: Navigation::Piles,
});
