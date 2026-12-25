use super::builders::constitution;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("british-constitution", "British Constitution", None);

pub fn british_constitution() -> Arc<GameSpec> {
    constitution(
        IDENTITY,
        Link {
            colour: ColourRule::Alternating,
            ..Link::ANY.step(RankStep::Descending)
        },
        EmptyAccepts::Any,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, british_constitution, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Every card climbs through four rows before it can go home.",
        layout: "The deck has no Queens and Kings. The Aces start the foundations. Under them lie four rows of eight open cards. The other 48 cards are the stock.",
        objective: "Build the eight foundations up in suit from Ace to Jack.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Only cards of the top row go to the foundations.",
            "Build the places down in alternating colours, one card at a time.",
            "A card can only move from its row to the row above it. Cards of the waste go to the bottom row.",
            "An empty place takes any card of the row below it. An empty place in the bottom row takes the top card of the waste at once.",
        ],
        tip: "A gap in a middle row lifts one more card from below. Fill it from the row under it before you play on.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "rows", "no queens or kings", "no redeal"],
});
