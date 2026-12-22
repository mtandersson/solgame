use std::sync::Arc;

use super::builders::{finish_variant, variant};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("relaxed-spider", "Relaxed Spider", None);
pub const RELAXED_SPIDER: &str = IDENTITY.key;

pub fn relaxed_spider() -> Arc<GameSpec> {
    let mut spec = variant(SpiderProfile::FourSuit, IDENTITY);
    spec.deal_row
        .as_mut()
        .expect("Spider stock rows")
        .require_no_empty = false;
    finish_variant(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, relaxed_spider, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Spider,
    rules: RuleText {
        summary: "Keep normal suited runs, but deal a row without filling the gaps first.",
        layout: "Two decks form ten columns, the first four with six cards and the rest with five. Only the top card of each shows.",
        stock: "Deal one card onto each column, including empty ones. The stock starts with 50 cards and has no redeal.",
        tip: "An empty column can help sort a run, so consider using it before a deal fills it.",
        objective: "Clear eight suited King-to-Ace runs.",
        moves: &[
            "Place a card one rank lower on any suit; Kings can only go into empty columns.",
            "Move a single card or an exposed descending group of one suit.",
            "You can move a mixed descending sequence when enough spare empty columns are available.",
            "Any movable card or group may go into a gap. Turn up hidden cards left uncovered.",
            "A complete King-to-Ace run in one suit clears automatically.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["runs", "two decks", "stock rows"],
    navigation: Navigation::Piles,
});
