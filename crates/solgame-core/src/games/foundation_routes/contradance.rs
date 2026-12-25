use super::two_way::{finished, kind, table, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("contradance", "Contradance", None);

pub fn contradance() -> Arc<GameSpec> {
    finished(table(
        IDENTITY,
        2,
        Supply::Waste(1),
        [
            kind(2, Rank::Five, RankStep::DescendingWrap, 6).empty(),
            kind(2, Rank::Six, RankStep::Ascending, 7).empty(),
        ],
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, contradance, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Captive Queens with two decks and only two rounds. It is seldom won.",
        layout: "All 104 cards are the stock, and sixteen foundations start empty.",
        tip: "Play every card that fits. Equal cards are worth the same, so it does not matter which of two foundations you choose.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "no columns", "one redeal"],
}).also_called(&["Cotillion"]);
