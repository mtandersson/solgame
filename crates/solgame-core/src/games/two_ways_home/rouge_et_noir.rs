use super::builders::by_colour;
use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rouge-et-noir", "Rouge et Noir", None);

pub fn rouge_et_noir() -> Arc<GameSpec> {
    let table = Table {
        opening: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![8, 7, 6, 5, 4, 3, 2, 1, 1, 0],
            face_up_tail: 1,
        }],
        ..Table::new(2, 10, Feed::Rows)
    };
    by_colour(table, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rouge_et_noir, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Half of the cards go home one by one, the other half in whole runs.",
        layout: "The first eight columns hold eight cards down to one, the ninth holds one card and the last is empty. Only the last card of each is open. The other 67 cards are the stock.",
        objective: "Four foundations are built up in one colour from Ace to King, two of them red and two black. The other four take whole runs from King to Ace in alternating colours, two of them from a red King and two from a black one.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together.",
            "Only a King, or a run headed by a King, can fill an empty column.",
            "A full run from King to Ace in alternating colours goes to its foundation by itself. Single cards never go there, and no card comes back from the foundations.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "Decide early which Kings carry the long runs, and send the other cards of those colours home one by one.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "by colour", "stock rows", "runs home"],
    navigation: Navigation::Piles,
});
