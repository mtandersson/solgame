use super::builders::{thinned, CLOSES_UP, DESKTOP, LAYOUT, PICK_ENDS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("seven-up", "Seven Up", None);

pub fn seven_up() -> Arc<GameSpec> {
    thinned(
        IDENTITY,
        Vec::new(),
        (
            PairMatch::Stretch(StretchRule::Total {
                unit: 7,
                times: 8,
                most: 4,
                court_as_ten: false,
            }),
            PairReach::InRow,
        ),
        SingleRemoval::Rank(Rank::Seven),
        52,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, seven_up, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Row,
    rules: RuleText {
        summary: "Take small groups worth a multiple of seven out of a long row.",
        layout: LAYOUT,
        objective: "Take away all 52 cards.",
        moves: &[
            "Take away a Seven alone.",
            "Take away two, three or four cards that lie side by side and add up to 7, 14, 21 or another multiple of seven.",
            "An Ace counts as one, a Jack as 11, a Queen as 12 and a King as 13.",
            PICK_ENDS,
            CLOSES_UP,
        ],
        tip: "The whole deck is worth a multiple of seven, so what is left always is too. Watch that no large group of cards is left that cannot be split.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one row", "arithmetic", "removal"],
    navigation: Navigation::Piles,
})
.also_called(&["Seventh Wonder", "The Magic Seven"]);
