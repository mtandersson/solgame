use super::monte_carlo::monte_carlo;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("monte-carlo-two-decks", "Monte Carlo (2 Decks)", None);

pub fn monte_carlo_two_decks() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(monte_carlo());
    spec.rename(IDENTITY);
    spec.decks = 2;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, monte_carlo_two_decks, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::FiveByFive),
    family: Family::Pairs,
    rules: RuleText {
        summary: "Monte Carlo with two decks on the same five rows.",
        layout: "Twenty-five open cards lie in five rows of five. The other 79 cards are the stock.",
        tip: "With eight cards of each rank a full table nearly always has pairs. Save a choice for the end, when the stock is empty.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "equal ranks", "neighbours", "closing up"],
});
