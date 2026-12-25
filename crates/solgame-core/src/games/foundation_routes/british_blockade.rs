use super::rows::rows_of_ten;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("british-blockade", "British Blockade", None);

pub fn british_blockade() -> Arc<GameSpec> {
    rows_of_ten(IDENTITY, true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, british_blockade, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Even),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Rows of ten that lock each other in, where the stock closes every gap at once.",
        layout: "One Ace and one King of each suit start the foundations. Ten open cards lie in a row, with room for five more rows below. The other 86 cards are the stock.",
        objective: "Bring all cards to the foundations: half of them up in suit from the Ace, the others down in suit from the King.",
        stock: "Press the stock when you are stuck: ten new cards start the next row. There is no redeal.",
        moves: &[
            "A card can go to a foundation if the place above it or the place below it is empty. The cards of the first and the sixth row are always free.",
            "A card from the stock fills each gap at once.",
            "There is no other building.",
        ],
        tip: "When both an Ace foundation and a King foundation want a card, look at which neighbours it sets free before you choose one of the two equal cards.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "rows", "no redeal"],
    navigation: Navigation::Piles,
});
