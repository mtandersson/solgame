use super::brisbane::brisbane;
use super::builders::{fill_gaps_with_any, renamed};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("queensland", "Queensland", None);

pub fn queensland() -> Arc<GameSpec> {
    let mut spec = renamed(brisbane(), IDENTITY);
    for rule in &mut spec.rules {
        if (rule.from, rule.to) == (ZoneRole::Tableau, ZoneRole::Tableau) {
            rule.onto = Link::DOWN_IN_SUIT;
        }
    }
    fill_gaps_with_any(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, queensland, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Brisbane built in suit, where any card may start a column.",
        layout: "Seven columns start with 5, 6, 7, 7, 8, 9 and 10 cards. Five are open in the first three columns and four in each of the others.",
        tip: "An empty column takes any card with all that lies on it. Use it to split a long tail where it hurts most.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["yukon family", "same suit", "mixed exposed tails"],
    navigation: Navigation::Piles,
});
