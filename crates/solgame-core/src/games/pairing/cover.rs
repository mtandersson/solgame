use super::refill_pairs::refill_pairs;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cover", "Cover", None);

pub fn cover() -> Arc<GameSpec> {
    refill_pairs(
        IDENTITY,
        4,
        |column| (column, 1),
        PairMatch::SameSuit,
        SingleRemoval::Never,
        48,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cover, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::FourDiscard),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Discard two cards of the same suit, over and over.",
        layout: "Four open cards lie in a row. The other 48 cards are the stock.",
        objective: "Discard 48 cards, so that one card of each suit is left.",
        tip: "With three or four cards of one suit you choose which two leave. The rest is luck, so play fast.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["same suit", "pairs", "quick"],
    navigation: Navigation::Piles,
});
