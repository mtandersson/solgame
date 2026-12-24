use super::australian_patience::australian_patience;
use super::builders::renamed;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("tasmanian-patience", "Tasmanian Patience", None);

pub fn tasmanian_patience() -> Arc<GameSpec> {
    let mut spec = renamed(australian_patience(), IDENTITY);
    spec.stock = Some(StockPolicy {
        draw: 3,
        redeals: Redeals::Unlimited,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tasmanian_patience, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Australian Patience by threes, with endless redeals.",
        layout: "Seven columns start with four open cards each. The 24 remaining cards are the stock.",
        tip: "Playing one card from the waste changes which cards you reach in the next pass.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["yukon family", "same suit", "draw three"],
    navigation: Navigation::Piles,
});
