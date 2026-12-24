use super::table::Table;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("german-freecell", "German FreeCell", None);

pub fn german_freecell() -> Arc<GameSpec> {
    let mut spec = Table {
        max_run: MaxRun::OneWithEmptyBuffers,
        ..Table::new(1, 7, 4)
    }
    .spec(IDENTITY);
    let cells = spec.zones.iter_mut();
    let cells = cells.filter(|zone| zone.role == ZoneRole::Cell);
    for (cell, suit) in cells.zip(Suit::ALL) {
        cell.fixed_suit = Some(suit);
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, german_freecell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with one cell for each suit.",
        layout: "All 52 cards lie open in seven columns: eight cards in the first three and seven in the others. Each of the four empty cells takes only cards of its own suit.",
        tip: "Two cards of one suit cannot wait at the same time. Look at the suits before you dig.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["suited cells", "open tableau", "seven columns"],
    navigation: Navigation::Piles,
});
