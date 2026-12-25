use super::cats_tail::homes_beside;
use super::table::Table;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("snake", "Snake", None);

pub fn snake() -> Arc<GameSpec> {
    let spec = Table {
        deal: vec![DealStep::PilesFromRank {
            role: ZoneRole::Tableau,
            rank: Rank::King,
            home: Some(Rank::Ace),
            first: false,
        }],
        max_run: MaxRun::FreeCellsOnly,
        empty: EmptyAccepts::None,
        ..Table::new(2, 9, 7)
    }
    .spec(IDENTITY);
    homes_beside(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, snake, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Uneven columns that begin with Kings, seven cells, and the Aces out of the way.",
        layout: "The Aces start the foundations as they turn up. The other cards lie open in up to nine columns, and each King begins a new one. Seven cells are empty.",
        tip: "Empty cells are all that lets you carry a run. Keep three or four of them free.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "uneven columns", "seven cells", "all cards open"],
    navigation: Navigation::Piles,
});
