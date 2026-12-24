use super::waste_heaps::six_beside;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("housefly", "Housefly", None);

pub fn housefly() -> Arc<GameSpec> {
    six_beside(IDENTITY, 6)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, housefly, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Gnat with six heaps.",
        layout: "The four Aces start the foundations and six open cards form the reserve. One open card lies beside the stock of 41, and six heaps start empty.",
        tip: "Two more heaps leave room to keep the suits apart where their next cards are far away.",
        moves: &[
            "Put the open card beside the stock on any heap, whatever its rank and suit, or on its foundation.",
            "The last card of a heap and each card in the reserve can only go to their foundations.",
            "Nothing refills the reserve.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["six heaps", "six open cards", "same suit"],
    navigation: Navigation::Piles,
});
