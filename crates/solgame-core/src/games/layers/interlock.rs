use super::builders::{layers, COVERED, DESKTOP, DROP};
use crate::games::klondike::table::{equal, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("interlock", "Interlock", None);

pub fn interlock() -> Arc<GameSpec> {
    let feed = Feed::Waste {
        draw: 1,
        redeals: Redeals::Unlimited,
    };
    let table = Table {
        opening: equal(30, 1, 1),
        ..Table::new(1, 30, feed)
    };
    layers(IDENTITY, &[9, 10, 11], table).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, interlock, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike on a wall of cards that lie across each other.",
        layout: "Thirty open cards lie in three rows of nine, ten and eleven. Each row covers the one before it. The other 22 cards are the stock.",
        moves: &[
            "Build the foundations up in suit from Ace to King.",
            "Every card of the wall starts a column. Build down in alternating colours, and move single cards or whole runs.",
            COVERED,
            DROP,
            "A King or a run from a King can go to an empty place in the back row. The other places stay empty.",
        ],
        tip: "A card that lies on two others holds both of them. Look for columns that can drop down: that clears a place in front without using up another column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["klondike style", "overlapping", "drop down", "unlimited redeals"],
    navigation: Navigation::Piles,
});
