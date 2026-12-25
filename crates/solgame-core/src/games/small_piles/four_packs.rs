use super::builders::packs;
use crate::games::klondike::table::SAME_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("four-packs", "Four Packs", None);

pub fn four_packs() -> Arc<GameSpec> {
    let up = SAME_SUIT.step(RankStep::AscendingWrap);
    packs(
        IDENTITY,
        10,
        1,
        up,
        MaxRun::WholeRun,
        WinRule::SortedColumns(up),
    )
    .finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, four_packs, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Sort two decks into four columns, with one suit twice over in each.",
        layout: "Ten columns hold one open card each. The other 94 cards are the stock.",
        objective: "Sort the cards into four columns of 26, each from Ace up to King twice over in one suit.",
        stock: "Turn one card at a time to the waste. The waste can be turned over once.",
        moves: &[
            "Build the columns up in suit. An Ace goes on a King.",
            "A column can only be moved as a whole, onto a card that takes its first one.",
            "Any card from the waste, and any whole column, can fill an empty column.",
        ],
        tip: "A column moves only as a whole, so think before you put a card on it. In the end only columns that begin with an Ace count.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "columns up", "same suit", "one redeal"],
});
