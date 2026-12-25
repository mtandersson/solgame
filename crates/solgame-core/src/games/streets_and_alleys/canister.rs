use crate::games::freecell::table::{Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("canister", "Canister", None);

pub fn canister() -> Arc<GameSpec> {
    Table {
        build: ANY_SUIT,
        max_run: MaxRun::Unlimited,
        ..Table::new(1, 8, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    canister,
    CatalogDetails {
        desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 340 }),
        family: Family::Castles,
        rules: RuleText {
            summary: "The whole deck is open and runs of any suit move as one.",
            layout:
                "The first four columns hold seven open cards each and the other four hold six.",
            tip: "Clear one column early. After that almost any run can be moved.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["open information", "mixed runs", "eight columns"],
    },
);
