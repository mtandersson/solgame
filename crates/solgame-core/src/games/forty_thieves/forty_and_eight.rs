use super::builders::base;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("forty-and-eight", "Forty and Eight", None);
pub const FORTY_AND_EIGHT: &str = IDENTITY.key;

pub fn forty_and_eight() -> Arc<GameSpec> {
    let mut spec = base(IDENTITY.key, IDENTITY.title);
    spec.zones
        .retain(|zone| zone.role != Tableau || zone.grid.0 < 8);
    spec.deal[0] = DealStep::open(Tableau, vec![5; 8]);
    spec.stock = Some(StockPolicy::new(1, Redeals::Limited(1)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, forty_and_eight, CatalogDetails {
    desktop: DesktopProfile::columns(Strip::EightCompact),
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build suited foundations with eight open columns and one stock recycle.",
        layout: "Two decks supply eight columns of five open cards each. The 64 undealt cards become the stock.",
        tip: "Keep available low cards accessible so you can bring both foundations of the same suit into play.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "same suit", "single cards", "one redeal"],
});
