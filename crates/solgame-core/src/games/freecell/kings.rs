use super::cats_tail::homes_beside;
use super::table::Table;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kings", "Kings", None);

pub fn kings() -> Arc<GameSpec> {
    let spec = Table {
        deal: vec![DealStep::PilesFromRank {
            role: Tableau,
            rank: Rank::King,
            home: None,
            first: true,
        }],
        max_run: MaxRun::Unlimited,
        empty: EmptyAccepts::None,
        ..Table::new(2, 8, 8)
    }
    .spec(IDENTITY);
    homes_beside(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kings, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Every King heads a column of its own.",
        layout: "Both decks lie open in eight columns. Each King starts a new column, so the lengths differ from deal to deal. Eight cells start empty.",
        tip: "Empty columns stay empty, so never count on them. Use the cells to dig in the longest column first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "kings at the bottom", "temporary cells", "open information"],
});
