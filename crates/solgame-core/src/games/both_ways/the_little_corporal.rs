use super::builders::{dealt_homes, homes_go_one_way, table, with_heap, NO_STOCK};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("the-little-corporal", "The Little Corporal", None);

pub fn the_little_corporal() -> Arc<GameSpec> {
    let heights = vec![4, 5, 5, 5, 5, 5, 5, 5, 5, 4];
    let mut spec = table(IDENTITY, heights, &dealt_homes());
    homes_go_one_way(&mut spec);
    with_heap(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, the_little_corporal, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "One heap takes any number of cards, but only its top card comes back.",
        layout: "Four cards of one rank start the foundations. Ten columns hold the other 48 cards, all open: four in the first and the last and five in the others. The heap beside the foundations is empty.",
        stock: NO_STOCK,
        moves: &[
            "The top card of a column or the heap can go to a foundation. Cards do not come back from there.",
            "Build the columns up or down in suit, one card at a time. You can turn around whenever you like, and Ace and King are neighbours.",
            "Any card can go to an empty column.",
            "Any card from a column can go to the heap. Only its top card can leave, to a foundation or an empty column.",
        ],
        tip: "Lay cards on the heap in the opposite order to the one in which the foundations need them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["both ways", "one heap", "all cards open"],
    navigation: Navigation::Piles,
});
