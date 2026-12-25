use super::rows::rows_of_ten;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("parallels", "Parallels", None);

pub fn parallels() -> Arc<GameSpec> {
    rows_of_ten(IDENTITY, false)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, parallels, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Even),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Rows of ten that lock each other in, and gaps that only a new deal fills.",
        layout: "One Ace and one King of each suit start the foundations. Ten open cards lie in a row, with room for five more rows below. The other 86 cards are the stock.",
        objective: "Bring all cards to the foundations: half of them up in suit from the Ace, the others down in suit from the King.",
        stock: "Press the stock to fill all gaps. If there are none, ten new cards start the next row. There is no redeal.",
        moves: &[
            "A card can go to a foundation if the place above it or the place below it is empty. The cards of the first and the sixth row are always free.",
            "A gap stays open until you deal.",
            "There is no other building.",
        ],
        tip: "Deal late. A gap frees the cards above and below it, and the next deal closes it again.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "rows", "no redeal"],
    navigation: Navigation::Piles,
});
