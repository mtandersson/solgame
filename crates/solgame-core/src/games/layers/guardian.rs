use super::builders::{layers, DESKTOP};
use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("guardian", "Guardian", None);

pub fn guardian() -> Arc<GameSpec> {
    let feed = Feed::Waste {
        draw: 3,
        redeals: Redeals::Unlimited,
    };
    let table = Table {
        opening: vec![DealStep::OpenTails {
            role: ZoneRole::Tableau,
            columns: [vec![(1, 0); 7], vec![(1, 1); 5]].concat(),
        }],
        empty: EmptyAccepts::Any,
        ..Table::new(1, 12, feed)
    };
    layers(IDENTITY, &[3, 4, 5], table).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, guardian, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Klondike,
    rules: RuleText {
        summary: "A small wall in which one card can guard several others.",
        layout: "Twelve cards lie in rows of three, four and five. Each row covers the one before it. Only the five cards of the front row are open. The other 40 cards are the stock.",
        moves: &[
            "Build the foundations up in suit from Ace to King.",
            "Every card of the wall starts a column. Build down in alternating colours, and move single cards or whole runs.",
            "A face-down card is turned up as soon as no card of the next row lies on it.",
            "A column that is all that lies on an open card may go down onto that card, if it fits there. The whole column has to go.",
            "Any card or run can go to an empty place in the back row. The other places stay empty.",
        ],
        tip: "Clear the front row first and in the middle, because those cards guard the most. The three back places are your only free columns.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["klondike style", "overlapping", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
