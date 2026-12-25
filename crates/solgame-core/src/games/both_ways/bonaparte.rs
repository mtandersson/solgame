use super::builders::{dealt_homes, homes_go_one_way, table, with_heap, NO_STOCK};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bonaparte", "Bonaparte", None);

pub fn bonaparte() -> Arc<GameSpec> {
    let mut spec = table(IDENTITY, vec![6; 8], &dealt_homes());
    homes_go_one_way(&mut spec);
    with_heap(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bonaparte, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::FreeCell,
    rules: RuleText {
        summary: "The Little Corporal on eight columns of six cards.",
        layout: "Four cards of one rank start the foundations. Eight columns hold six open cards each. The heap beside the foundations is empty.",
        stock: NO_STOCK,
        moves: &[
            "The top card of a column or the heap can go to a foundation. Cards do not come back from there.",
            "Build the columns up or down in suit, one card at a time. You can turn around whenever you like, and Ace and King are neighbours.",
            "Any card can go to an empty column.",
            "Any card from a column can go to the heap. Only its top card can leave, to a foundation or an empty column.",
        ],
        tip: "Two columns fewer make the heap deeper. Empty a column before the heap holds a card that you need soon.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["both ways", "one heap", "all cards open"],
});
