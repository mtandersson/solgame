use super::mount_olympus::olympus;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("zeus", "Zeus", None);

pub fn zeus() -> Arc<GameSpec> {
    let empty = EmptyAccepts::EitherRank(Rank::King, Rank::Queen);
    olympus(IDENTITY, 4, empty)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, zeus, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Mount Olympus with four cards in each column, where only Kings and Queens start a new one.",
        layout: "All Aces and Twos start the foundations. Nine columns hold four open cards each, and the other 52 cards are the stock.",
        moves: &[
            "Build the foundations up in suit by twos.",
            "Build the columns down in suit by twos. Runs built that way move together.",
            "A card from the stock fills an empty column at once. When the stock is empty, only a King, a Queen or a run that starts with one can go there.",
        ],
        tip: "The stock fills a column that you empty. Use that to turn up the cards you need before you deal a whole row.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "rank steps", "stock rows"],
    navigation: Navigation::Piles,
});
