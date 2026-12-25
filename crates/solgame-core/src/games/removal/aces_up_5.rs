use super::aces_up::aces;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("aces-up-5", "Aces Up 5", None);

pub fn aces_up_5() -> Arc<GameSpec> {
    let mut spec = aces(IDENTITY, 5);
    spec.deal_row = Some(DealRowRule::to(Tableau));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, aces_up_5, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Aces Up with a fifth column.",
        layout: "Five open cards start the columns. The other 47 cards are the stock, dealt five at a time and two at the end.",
        objective: "Discard 48 cards so only the four Aces remain.",
        moves: &[
            "A top card may go to the discard pile if another exposed top of its suit ranks higher. Ace ranks above King.",
            "A single top card may move to an empty column. You cannot build onto an occupied one.",
        ],
        tip: "Five columns show more suits at a time than there are. Two cards of one suit are always in sight.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["same suit", "discard", "ace high", "five columns"],
});
