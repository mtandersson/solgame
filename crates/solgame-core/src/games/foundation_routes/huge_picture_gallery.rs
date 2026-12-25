use super::gallery::pictures;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("huge-picture-gallery", "Huge Picture Gallery", None);

pub fn huge_picture_gallery() -> Arc<GameSpec> {
    pictures(IDENTITY, 4)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, huge_picture_gallery, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Gallery),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Picture Gallery with four decks and sixteen piles in each row.",
        layout: "Three rows of sixteen piles hold one open card each, and so does a row of sixteen reserves below. The other 144 cards are the stock.",
        objective: "Set all Aces aside and fill the rows: each pile of the first row goes from Four to Seven, Ten and King, of the second from Three to Six, Nine and Queen, and of the third from Two to Five, Eight and Jack, in suit.",
        stock: "Press the stock to deal one card onto each reserve. There is no redeal.",
        moves: &[
            "An Ace goes to the Aces, wherever it lies on top.",
            "An empty place in a row takes only a card of the rank that starts this row. A card that lies in the wrong row can move to a place in its own.",
            "Build each pile up in suit by threes, from the rank of its row. A pile that starts with another rank takes no cards.",
            "An empty reserve gets a card from the stock at once. When the stock is empty, any single card can go there.",
        ],
        tip: "Free places in the rows first. A place that opens there gives the next Two, Three or Four somewhere to go, and with it the cards that follow.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "rank steps", "rows", "no redeal"],
    navigation: Navigation::Piles,
});
