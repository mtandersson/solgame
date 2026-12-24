use super::waste_heaps::{aces_first, heaps, UP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("puss-in-the-corner", "Puss in the Corner", None);

pub fn puss_in_the_corner() -> Arc<GameSpec> {
    let colour = Link {
        colour: ColourRule::Same,
        ..UP
    };
    let mut spec = heaps(IDENTITY, 1, 4, colour);
    aces_first(&mut spec);
    spec.gather = Some(GatherRule {
        redeals: 1,
        heights: vec![0; 4],
        order: GatherOrder::RowsFromRight,
        cells: false,
        shuffled: false,
        with_stock: false,
        faces: GatherFaces::Open,
        first: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, puss_in_the_corner, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Four heaps, foundations in one colour, and a second round with the heaps.",
        layout: "The four Aces start the foundations. One open card lies beside the stock of 47, and four heaps start empty.",
        stock: "The next card turns up as soon as the last one is played. Once all cards are played you may gather the heaps, from right to left and each from its bottom card up, and turn them up again in that order. This can be done once.",
        tip: "The second round brings each heap back from its bottom card up, the last heap first. Sort the heaps with that order in mind.",
        objective: "Build four foundations up from Ace to King, two in red and two in black. The suits may change within a colour.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["four heaps", "same colour", "one redeal"],
    navigation: Navigation::Piles,
});
