use super::waste_heaps::{heaps, with_reserve, UP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fanny", "Fanny", None);

pub fn fanny() -> Arc<GameSpec> {
    let hidden = DealStep::Heights {
        role: Reserve,
        heights: vec![12],
        face_up_tail: 1,
    };
    let mut spec = heaps(IDENTITY, 2, 5, UP);
    spec.flip_exposed = true;
    with_reserve(spec, vec![hidden])
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fanny, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Frog with a hidden reserve of twelve.",
        layout: "Twelve cards form the reserve, and only the top one is open. One open card lies beside the stock of 91, and five heaps start empty.",
        tip: "You do not know what the reserve holds. Play from it as early as you can, so that the surprises come while there is still room.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "any suit", "heaps", "hidden reserve"],
});
