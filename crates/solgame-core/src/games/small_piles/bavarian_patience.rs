use super::builders::packs;
use crate::games::klondike::table::ANY_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("bavarian-patience", "Bavarian Patience", None);

pub fn bavarian_patience() -> Arc<GameSpec> {
    let up = ANY_SUIT.step(RankStep::AscendingWrap);
    let win = WinRule::PilesLeft {
        role: Tableau,
        count: 8,
    };
    let mut spec = packs(IDENTITY, 10, 0, up, MaxRun::One, win);
    for column in &mut spec.zones {
        if column.role == Tableau {
            column.capacity = Some(13);
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bavarian_patience, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "German Patience with two more columns to work with.",
        layout: "Ten columns hold one open card each. The other 94 cards are the stock.",
        objective: "Place all cards in eight columns of thirteen. A column can start with any card and goes up from there, whatever the suits. The other two columns must be empty in the end.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Build the columns up whatever the suit, one card at a time. An Ace goes on a King.",
            "A column holds at most thirteen cards.",
            "Any card can fill an empty column.",
        ],
        tip: "In the end two of the ten columns must be empty. Decide early which cards those will be.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "columns up", "any suit", "no foundations"],
});
