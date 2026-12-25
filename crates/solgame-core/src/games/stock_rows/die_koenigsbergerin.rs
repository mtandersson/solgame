use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("die-koenigsbergerin", "Die Koenigsbergerin", None);

pub fn die_koenigsbergerin() -> Arc<GameSpec> {
    let mut spec = Table {
        empty: EmptyAccepts::Any,
        opening: vec![DealStep::RowsWithoutRank {
            role: ZoneRole::Tableau,
            rows: 3,
            rank: Rank::Ace,
        }],
        ..Table::new(2, 8, Feed::Rows)
    }
    .spec(IDENTITY);
    if let Some(row) = &mut spec.deal_row {
        row.width = DealRowWidth::RankSentHome(Rank::Ace);
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, die_koenigsbergerin, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Gypsy with open cards, where the Aces go home while you deal.",
        layout: "Eight columns hold three open cards each. An Ace that turns up goes to a foundation, and the next card takes its place. The other cards are the stock.",
        stock: "Deal one open card onto each column, empty ones too. An Ace goes to a foundation instead, and its column gets the next card. The last row may be short. There is no redeal.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together. Any card or run can fill an empty column.",
            "No card comes back from the foundations.",
        ],
        tip: "No Ace is ever buried, but a Two can be. Keep the Twos free when a new row comes.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "open tableau", "stock rows"],
    navigation: Navigation::Piles,
})
.also_called(&["Die Konigsbergerin"]);
