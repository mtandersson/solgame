use crate::games::freecell::table::{Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("spanish", "Spanish", None);

pub fn spanish() -> Arc<GameSpec> {
    Table {
        build: ANY_SUIT,
        ..Table::new(1, 13, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    spanish,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::BakersDozen,
        rules: RuleText {
            summary: "Baker’s Dozen where gaps can be filled.",
            layout: "Thirteen columns hold four open cards each. Kings stay where they fall.",
            tip: "A buried King costs little here. Move it to the first empty column.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["thirteen columns", "open information", "any suit"],
        navigation: Navigation::Piles,
    },
);
