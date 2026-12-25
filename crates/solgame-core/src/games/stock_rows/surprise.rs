use crate::games::klondike::table::pocket;
use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("surprise", "Surprise", None);

pub fn surprise() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![1, 2, 3, 4, 5, 6, 5, 4, 3, 2, 1],
            face_up_tail: 1,
        }],
        takeback: true,
        ..Table::new(2, 11, Feed::Rows)
    }
    .spec(IDENTITY);
    pocket(&mut spec, 3);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, surprise, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "A pocket for three cards opens when the stock has run out.",
        layout: "Eleven columns hold one card, then one more each up to six in the middle, and down to one again. Only the last card of each is open. The other 68 cards are the stock. A pocket beside the columns stays closed until the stock is empty.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together. Only a King, or a run headed by a King, can fill an empty column.",
            "Once the stock is empty, single cards can go to the pocket, up to three. The last card in it can go back to a column or on to a foundation.",
            "The top card of a foundation can go back to a column where it fits.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "The pocket has room for only three cards, but it comes when you need it most. Do not fill it with cards you could place in a column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "hidden cards", "stock rows", "pocket"],
    navigation: Navigation::Piles,
});
