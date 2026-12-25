use super::triple_alliance::eighteen_piles;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new(
    "triple-alliance-two-decks",
    "Triple Alliance (2 Decks)",
    None,
);

pub fn triple_alliance_two_decks() -> Arc<GameSpec> {
    eighteen_piles(IDENTITY, 2, 6, 4)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_alliance_two_decks, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Fans(9)),
    family: Family::Pairs,
    rules: RuleText {
        summary: "Triple Alliance with two decks in the same eighteen fans.",
        layout: "All cards lie open in eighteen piles, sixteen with six cards and two with four. The three cells are empty.",
        objective: "Bring 102 cards to the foundation, so that two cards are left.",
        moves: &[
            "Bring three top cards of neighbouring ranks to the cells, in any order, such as 6, 5 and 7. The suits do not matter.",
            "King and Ace are neighbours, so Queen, King and Ace belong together, and so do King, Ace and 2.",
            "As soon as the three cells are full, their cards go to the foundation.",
            "A card in a cell cannot go back to the piles.",
        ],
        tip: "Keep the piles about equally high. The last sets need three piles that still hold cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "runs of three", "all cards open", "cells"],
});
