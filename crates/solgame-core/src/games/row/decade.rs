use super::builders::{thinned, CLOSES_UP, DESKTOP, LAYOUT, PICK_ENDS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("decade", "Decade", None);

pub fn decade() -> Arc<GameSpec> {
    thinned(
        IDENTITY,
        Vec::new(),
        (
            PairMatch::Stretch(StretchRule::Total {
                unit: 10,
                times: 3,
                most: 13,
                court_as_ten: true,
            }),
            PairReach::InRow,
        ),
        SingleRemoval::Never,
        52,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, decade, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Row,
    rules: RuleText {
        summary: "Take groups worth 10, 20 or 30 out of a long row.",
        layout: LAYOUT,
        objective: "Take away all 52 cards.",
        moves: &[
            "Take away two or more cards that lie side by side and add up to 10, 20 or 30.",
            "An Ace counts as one, and Jacks, Queens and Kings count as ten.",
            PICK_ENDS,
            CLOSES_UP,
        ],
        tip: "Tens and court cards go in pairs or threes, so keep them close to each other. Small groups leave more choices than large ones.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["one row", "arithmetic", "removal"],
    navigation: Navigation::Piles,
})
.also_called(&["Ten Twenty Thirty"]);
