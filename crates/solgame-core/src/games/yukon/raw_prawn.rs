use super::australian_patience::australian_patience;
use super::builders::{fill_gaps_with_any, renamed};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("raw-prawn", "Raw Prawn", None);

pub fn raw_prawn() -> Arc<GameSpec> {
    let mut spec = renamed(australian_patience(), IDENTITY);
    fill_gaps_with_any(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, raw_prawn, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Australian Patience where any card may start a column.",
        layout: "Seven columns start with four open cards each. The 24 remaining cards are the stock.",
        tip: "An empty column can take a card from the waste that would otherwise bury the rest.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["yukon family", "same suit", "one pass"],
    navigation: Navigation::Piles,
});
