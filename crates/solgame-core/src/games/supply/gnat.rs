use super::waste_heaps::six_beside;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gnat", "Gnat", None);

pub fn gnat() -> Arc<GameSpec> {
    six_beside(IDENTITY, 4)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gnat, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Four heaps in suit, with the Aces at home and six open cards beside them.",
        layout: "The four Aces start the foundations and six open cards form the reserve. One open card lies beside the stock of 41, and four heaps start empty.",
        tip: "The six cards in the reserve cover nothing. Do not hurry them home, but keep the way open for the cards below them.",
        moves: &[
            "Put the open card beside the stock on any heap, whatever its rank and suit, or on its foundation.",
            "The last card of a heap and each card in the reserve can only go to their foundations.",
            "Nothing refills the reserve.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four heaps", "six open cards", "same suit"],
    navigation: Navigation::Piles,
});
