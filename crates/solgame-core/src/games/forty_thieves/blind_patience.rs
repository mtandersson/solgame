use crate::games::klondike::table::{Feed, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("blind-patience", "Blind Patience", None);

pub fn blind_patience() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = Table {
        opening: vec![DealStep::Heights {
            role: Tableau,
            heights: vec![4; 10],
            face_up_tail: 0,
        }],
        onto: ALTERNATING,
        run: ALTERNATING,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    for column in spec.zones.iter_mut().filter(|zone| zone.role == Tableau) {
        column.manual_last_reveal = true;
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, blind_patience, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "All columns are hidden, and you choose when to turn up a card.",
        layout: "Ten columns hold four hidden cards each. The other 64 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Build the columns down in alternating colours, one card at a time. An empty column takes any card.",
            "Any card can go on a hidden card at the end of a column.",
            "Press a hidden card at the end of a column to turn it up. You can do that whenever you like.",
        ],
        tip: "A hidden card takes everything, so turn up only as many as you need.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "alternating colours", "hidden cards", "no redeal"],
    navigation: Navigation::Piles,
});
