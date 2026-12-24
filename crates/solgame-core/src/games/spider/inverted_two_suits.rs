use super::spider;
use crate::games::inverted::inverted;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("inverted-spider-2suit", "Inverted Spider (two suits)", None);

pub fn inverted_two_suits() -> Arc<GameSpec> {
    inverted(spider(true), IDENTITY).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, inverted_two_suits, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::CountedRuns(10)), focus: FocusPolicy::ColumnsAndStock, ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider turned around, with two suits: build runs up from the Ace to the King.",
        layout: "Ten columns hold 54 cards, with six in each of the first four and five in each of the rest. Only the top cards show. Hearts and spades each appear in four copies per rank.",
        tip: "Prefer moves that keep a suit together: only a run of one suit moves as a whole.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["runs up", "two suits", "stock rows"],
    navigation: Navigation::Piles,
});
