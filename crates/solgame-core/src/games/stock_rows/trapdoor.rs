use crate::games::klondike::table::{equal, Feed, Table};
use crate::games::prelude::*;
use crate::games::shapes::builders::{column, lay_out, row};
use ZoneRole::{Foundation, Reserve, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trapdoor", "Trapdoor", None);

pub fn trapdoor() -> Arc<GameSpec> {
    let mut spec = Table {
        empty: EmptyAccepts::Any,
        opening: equal(8, 3, 1),
        takeback: true,
        ..Table::new(2, 8, Feed::Reserves { count: 8, cards: 1 })
    }
    .spec(IDENTITY);
    if let Some(row) = &mut spec.deal_row {
        row.width = DealRowWidth::DropsOnto(Tableau);
    }
    let homes = column(4, (9.5, 0.)).chain(column(4, (10.5, 0.)));
    lay_out(&mut spec, Foundation, homes);
    lay_out(&mut spec, Reserve, row(8, (1., 0.)));
    lay_out(&mut spec, Tableau, row(8, (1., 1.)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, trapdoor, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Every card from the stock first waits above its column.",
        layout: "Eight columns hold two hidden cards and one open card. Eight reserves, one for each column, hold one open card each. The other 72 cards are the stock.",
        stock: "The cards that are left in the reserves drop onto their columns. Then every reserve gets a new open card. There are nine such rows and no redeal.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together. Any card or run can fill an empty column.",
            "The cards in the reserves can go to the columns and the foundations. Nothing is put on a reserve.",
            "The top card of a foundation can go back to a column where it fits.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "You see the next row before it falls. Play a card from the reserve if it would block its column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserves", "stock rows"],
    navigation: Navigation::Piles,
});
