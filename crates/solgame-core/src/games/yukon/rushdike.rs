use super::builders::{deal_rows, renamed};
use crate::engine::klondike;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rushdike", "Rushdike", None);

pub fn rushdike() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::russian(), IDENTITY);
    deal_rows(&mut spec, DealStep::Staircase(ZoneRole::Tableau));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rushdike, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Russian Solitaire that starts small and grows by rows.",
        layout: "The seven columns hold one to seven cards, each with only its last card open. The other 24 cards are the stock.",
        tip: "Every row covers seven cards. Look at each suit once more before you deal.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["yukon family", "same suit", "stock rows"],
    navigation: Navigation::Piles,
});
