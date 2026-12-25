use super::builders::packs;
use crate::games::klondike::table::SAME_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eight-packs", "Eight Packs", None);

pub fn eight_packs() -> Arc<GameSpec> {
    let up = SAME_SUIT.step(RankStep::Ascending);
    packs(
        IDENTITY,
        10,
        2,
        up,
        MaxRun::Unlimited,
        WinRule::SortedColumns(up),
    )
    .finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eight_packs, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Sort two decks into eight suits, each in a column of its own.",
        layout: "Ten columns hold one open card each. The other 94 cards are the stock.",
        tip: "An Ace is the only card that can stay at the bottom of a column. Move runs onto each other to free the other places.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "columns up", "same suit", "two redeals"],
});
