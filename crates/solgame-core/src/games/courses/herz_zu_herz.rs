use super::builders::three_columns;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("herz-zu-herz", "Herz zu Herz", None);

pub fn herz_zu_herz() -> Arc<GameSpec> {
    three_columns(IDENTITY, Suit::Hearts, false).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, herz_zu_herz, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Knockout with hearts, and no new card for those that you take.",
        layout: "The deck has 32 cards, from the Seven up to the Ace. Three open cards start three columns, and the others are the stock.",
        objective: "Bring all eight hearts to the foundation.",
        stock: "Press the stock to deal an open card on each column, four times. The next press shuffles all cards that are left and deals a new first row. You can do that twice.",
        moves: &[
            "The top card of a column can go to the foundation if it is a heart. The card below it can be played next.",
            "Nothing else moves.",
        ],
        tip: "A heart under another card is out of reach until the next shuffle, so clear the hearts before you deal a new row.",
    },
    difficulty: Difficulty::Hard,
    tags: &["32 cards", "one suit", "quick", "luck"],
    navigation: Navigation::Piles,
});
