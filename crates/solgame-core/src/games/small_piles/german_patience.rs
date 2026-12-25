use super::builders::packs;
use crate::games::klondike::table::ANY_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("german-patience", "German Patience", None);

pub fn german_patience() -> Arc<GameSpec> {
    let up = ANY_SUIT.step(RankStep::AscendingWrap);
    let win = WinRule::PilesLeft {
        role: Tableau,
        count: 8,
    };
    let mut spec = packs(IDENTITY, 8, 0, up, MaxRun::One, win);
    for column in &mut spec.zones {
        if column.role == Tableau {
            column.capacity = Some(13);
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, german_patience, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "No foundations: the eight columns themselves have to grow to thirteen cards.",
        layout: "Eight columns hold one open card each. The other 96 cards are the stock.",
        objective: "Place all cards in eight columns of thirteen. A column can start with any card and goes up from there, whatever the suits.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Build the columns up whatever the suit, one card at a time. An Ace goes on a King.",
            "A column holds at most thirteen cards.",
            "Any card can fill an empty column.",
        ],
        tip: "Every card has to find its place, so do not let the waste grow. Two columns that wait for the same rank are one too many.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "columns up", "any suit", "no foundations"],
});
