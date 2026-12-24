use super::bristol::bristol;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("belvedere", "Belvedere", None);

pub fn belvedere() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(bristol());
    spec.rename(IDENTITY);
    let first_ace = DealStep::RanksToPiles {
        role: ZoneRole::Foundation,
        ranks: vec![Rank::Ace],
    };
    spec.deal.insert(0, first_ace);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, belvedere, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::EightMultiWaste),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Bristol with one Ace already in place.",
        layout: "One Ace starts a foundation. Eight columns have three open cards each, with Kings at the bottom of their own column.",
        tip: "The first foundation can run far ahead of the others. Let it take whatever it can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["three wastes", "any suit", "single cards", "no redeal"],
    navigation: Navigation::Piles,
});
