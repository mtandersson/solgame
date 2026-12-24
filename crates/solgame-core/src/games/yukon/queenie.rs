use super::builders::{deal_rows, renamed};
use crate::engine::klondike;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("queenie", "Queenie", None);
pub const QUEENIE: &str = IDENTITY.key;

pub fn queenie() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), IDENTITY);
    deal_rows(&mut spec, DealStep::OpenStaircase(ZoneRole::Tableau));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, queenie, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Move Yukon tails and decide when to deal another stock row.",
        layout: "The seven columns start fully open at heights one through seven. The other 24 cards form the stock.",
        tip: "Look past the top card when choosing a tail; the whole visible tail can travel.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["Yukon", "mixed exposed tails"],
    navigation: Navigation::Piles,
});
