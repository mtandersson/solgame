use super::australian_patience::australian_patience;
use super::builders::renamed;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("canberra", "Canberra", None);

pub fn canberra() -> Arc<GameSpec> {
    let mut spec = renamed(australian_patience(), IDENTITY);
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(1),
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, canberra, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Australian Patience with a second walk through the stock.",
        layout: "Seven columns start with four open cards each. The 24 remaining cards are the stock.",
        tip: "Leave a card on the waste if it would only be in the way. You meet it once more.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["yukon family", "same suit", "one redeal"],
    navigation: Navigation::Piles,
});
