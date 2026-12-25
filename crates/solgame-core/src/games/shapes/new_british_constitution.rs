use super::builders::constitution;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("new-british-constitution", "New British Constitution", None);

pub fn new_british_constitution() -> Arc<GameSpec> {
    constitution(
        IDENTITY,
        Link::ANY.step(RankStep::Descending),
        EmptyAccepts::Rank(Rank::Jack),
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, new_british_constitution, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "British Constitution where only Jacks rise into a gap.",
        layout: "The deck has no Queens and Kings. The Aces start the foundations. Under them lie four rows of eight open cards. The other 48 cards are the stock.",
        objective: "Build the eight foundations up in suit from Ace to Jack.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Only cards of the top row go to the foundations.",
            "Build the places down by rank, whatever the suits, one card at a time.",
            "A card can only move from its row to the row above it. Cards of the waste go to the bottom row.",
            "An empty place in the upper three rows takes only a Jack of the row below it. An empty place in the bottom row takes the top card of the waste at once.",
        ],
        tip: "Every suit fits, but gaps in the upper rows wait for a Jack. Build on the high cards first.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "rows", "no queens or kings", "no redeal"],
});
