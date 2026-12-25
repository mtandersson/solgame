use super::classic::golf;
use crate::games::jokers::with_loose_jokers;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("thieves", "Thieves", None);

pub fn thieves() -> Arc<GameSpec> {
    with_loose_jokers(golf(), IDENTITY, Course::JokersMatchAll).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, thieves, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        activation: Activation::PlayOnClick,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Golf with two jokers that go with every card.",
        layout: "Seven columns have five open cards each. One card starts the waste, and the other 18 cards are the stock. Two jokers are shuffled in with the deck.",
        objective: "Bring all cards of the columns to the waste.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Put the last card of a column on the waste if it is one rank higher or lower, whatever the suit. Ace and King are not neighbours.",
            "A joker goes on any card, and any card goes on a joker.",
            "Nothing is built on the columns, and an empty column stays empty.",
        ],
        tip: "A joker opens the way to any card. Use it to jump to the rank with the longest chain.",
    },
    difficulty: Difficulty::Easy,
    tags: &["jokers", "one rank up or down", "no redeal"],
});
