use super::table::{Table, ROWS};
use crate::games::klondike::table::with_reserves;
use crate::games::prelude::*;
use crate::games::shapes::builders::{column, lay_out, row};
use ZoneRole::{Foundation, Reserve, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trapdoor-spider", "Trapdoor Spider", None);

pub fn trapdoor_spider() -> Arc<GameSpec> {
    let tall = |i: u8| if i.is_multiple_of(3) { (5, 1) } else { (4, 1) };
    let columns = (0..10).map(tall).collect();
    let mut spec = Table {
        rows: Some(DealRowRule {
            to: Reserve,
            width: DealRowWidth::DropsOnto(Tableau),
            ..ROWS
        }),
        ..Table::spider(2, columns)
    }
    .spec(IDENTITY);
    with_reserves(&mut spec, 10, 1);
    let homes = column(4, (11.5, 0.)).chain(column(4, (12.5, 0.)));
    lay_out(&mut spec, Foundation, homes);
    lay_out(&mut spec, Reserve, row(10, (1., 0.)));
    lay_out(&mut spec, Tableau, row(10, (1., 1.)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, trapdoor_spider, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider where every card from the stock first waits above its column.",
        layout: "Four columns hold five cards and six hold four, each with only the last card open. Ten reserves, one for each column, hold one open card each. The other 50 cards are the stock.",
        stock: "The cards that are left in the reserves drop onto their columns. Then every reserve gets a new open card. There are five such rows and no redeal.",
        moves: &[
            "Build the columns down whatever the suit. Only cards in sequence in one suit move together.",
            "Any card or run can fill an empty column.",
            "The cards in the reserves can go to the columns. Nothing is put on a reserve.",
            "A run from King to Ace in one suit goes to a foundation by itself.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "You see the next row before it falls. Play a card from the reserve if it would block a run.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserves", "ten columns", "stock rows"],
    navigation: Navigation::Piles,
});
