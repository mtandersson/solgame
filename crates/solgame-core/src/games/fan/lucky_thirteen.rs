use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lucky-thirteen", "Lucky Thirteen", None);

pub fn lucky_thirteen() -> Arc<GameSpec> {
    lucky(IDENTITY, ANY_SUIT, EmptyAccepts::None)
}

/// Thirteen open columns of four, played one card at a time.
pub(super) fn lucky(identity: BuiltinIdentity, onto: Link, empty: EmptyAccepts) -> Arc<GameSpec> {
    Table {
        opening: equal(13, 4, 4),
        onto,
        run: onto,
        max_run: MaxRun::One,
        empty,
        ..Table::new(1, 13, Feed::Nothing)
    }
    .build(identity)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lucky_thirteen, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Baker's Dozen without its Kings moved out of the way. Simple rules, rare wins.",
        layout: "All 52 cards form thirteen open columns of four.",
        tip: "Find out which Aces and Twos lie deepest before the first move, and do not cover them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["columns of four", "open tableau", "any suit"],
    navigation: Navigation::Piles,
});
