use super::builders::renamed;
use crate::engine::klondike;
use crate::games::klondike::table::moves_left;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("yakutat-bay", "Yakutat Bay", None);

pub fn yakutat_bay() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), IDENTITY);
    moves_left(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, yakutat_bay, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Yukon,
    rules: RuleText {
        summary: "Yukon in which the columns break off and drift to the left.",
        layout: "Seven columns have one, six, seven, eight, nine, ten and eleven cards. All but the last five of each are hidden, and the first column is a single open card.",
        objective: "Build the four foundations up in suit from Ace to King.",
        stock: "There is no stock.",
        moves: &[
            "Build the columns down in alternating colours. Any open card moves with all the cards on top of it.",
            "When a column is empty, all open cards of the next column to the right move there at once.",
            "Only a King, with the cards on top of it, can fill the last column when it is empty.",
        ],
        tip: "An empty column takes the open cards of its neighbour and opens the card under them. Choose which column you empty.",
    },
    difficulty: Difficulty::Hard,
    tags: &["unordered groups", "automatic refills", "no stock"],
});
