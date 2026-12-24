use super::sorting::matching;
use super::table::KINGS_ONLY;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("curds-and-whey", "Curds and Whey", None);

pub fn curds_and_whey() -> Arc<GameSpec> {
    matching(IDENTITY, vec![(4, 4); 13], KINGS_ONLY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, curds_and_whey, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Build in suit, or stack cards of one rank to get at the cards below.",
        layout: "Thirteen columns of four open cards.",
        tip: "Stacks of equal cards are shelves, not progress. Take each one apart again before it buries a card you need.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "same suit or rank", "sorted columns"],
    navigation: Navigation::Piles,
});
