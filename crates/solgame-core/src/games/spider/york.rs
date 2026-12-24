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

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("york", "York", None);

pub fn york() -> Arc<GameSpec> {
    Table {
        onto: ROUND,
        run: ROUND_IN_SUIT,
        finish: Finish::Runs(ROUND_IN_SUIT),
        ..Table::spider(
            2,
            [vec![(8, 8); 2], vec![(9, 9); 8], vec![(8, 8); 2]].concat(),
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, york, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Every card open from the start, and runs that go round from Ace to King.",
        layout: "Two decks, all open. The first two and the last two columns hold eight cards, the eight in the middle nine.",
        tip: "A run can begin with any card. Pick the one that already has the longest piece.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "two decks", "round the corner"],
    navigation: Navigation::Piles,
});
