use super::cats_tail::homes_beside;
use super::table::Table;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("retinue", "Retinue", None);

pub fn retinue() -> Arc<GameSpec> {
    let spec = Table {
        deal: vec![DealStep::PilesFromRank {
            role: ZoneRole::Tableau,
            rank: Rank::King,
            home: Some(Rank::Ace),
            first: true,
        }],
        max_run: MaxRun::FreeCellsOnly,
        empty: EmptyAccepts::None,
        ..Table::new(2, 8, 8)
    }
    .spec(IDENTITY);
    homes_beside(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, retinue, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Eight Kings at the head of eight columns, each with a following of its own size.",
        layout: "The Aces start the foundations as they turn up. A King is dealt first, and every King begins a column, so all eight columns start with one. Eight cells are empty.",
        tip: "Every King is in its place from the start. Build on the short columns, where the King is near.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "Kings first", "eight cells", "all cards open"],
    navigation: Navigation::Piles,
});
