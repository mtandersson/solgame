use super::aces_up::aces;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fortunes", "Fortunes", None);

pub fn fortunes() -> Arc<GameSpec> {
    let mut spec = aces(IDENTITY, 4);
    spec.rules[0].max_run = MaxRun::Unlimited;
    spec.rules[0].run = Link::ANY;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fortunes, CatalogDetails {
    desktop: DesktopProfile::columns(Strip::FourDiscard),
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Aces Up where several cards may move to an empty column together.",
        layout: "Four open cards start the columns. The other 48 cards are the stock, dealt four at a time.",
        objective: "Discard 48 cards so only the four Aces remain.",
        moves: &[
            "A top card may go to the discard pile if another exposed top of its suit ranks higher. Ace ranks above King.",
            "Any card may move to an empty column, with all cards that lie on it. You cannot build onto an occupied column.",
        ],
        tip: "Split a column where a high card lies in the middle. It comes to the top once the cards above it have moved.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["same suit", "discard", "ace high", "move several cards"],
});
