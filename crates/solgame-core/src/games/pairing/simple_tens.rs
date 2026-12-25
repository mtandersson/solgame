use super::refill_pairs::refill_pairs;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simple-tens", "Simple Tens", None);

pub fn simple_tens() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(refill_pairs(
        IDENTITY,
        9,
        |index| (index % 3, index / 3),
        PairMatch::Sum(10),
        SingleRemoval::Never,
        40 - 4,
    ));
    spec.left_out = vec![Rank::Jack, Rank::Queen, Rank::King];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, simple_tens, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::ThreeByThree),
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Block Ten without court cards.",
        layout: "Nine open cards lie in three rows of three. The other 31 cards, from Ace to Ten, are the stock.",
        tip: "Two Fives go together too. Leave the choice between two equal cards for last.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["pairs", "sum 10", "forty cards", "automatic refill"],
});
