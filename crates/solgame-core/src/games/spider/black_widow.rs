use std::sync::Arc;

use super::builders::{finish_variant, variant};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::{GameSpec, MaxRun, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("black-widow", "Black Widow", None);
pub const BLACK_WIDOW: &str = IDENTITY.key;

pub fn black_widow() -> Arc<GameSpec> {
    let mut spec = variant(SpiderProfile::FourSuit, IDENTITY);
    let transfer = &mut spec.rules[0];
    transfer.max_run = MaxRun::Unlimited;
    transfer.run.suit = SuitRule::Any;
    finish_variant(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, black_widow, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Spider,
    rules: RuleText {
        summary: "Transfer a descending run in any mix of suits, but finish in suit.",
        layout: "With two decks, the first four columns hold six cards each and the other six hold five each. Only the top cards show.",
        stock: "Deal one card to every column when none is empty. The stock starts with 50 cards and cannot be recycled.",
        tip: "Mixed runs can move together, so save your empty columns for separating suits.",
        objective: "Clear eight suited King-to-Ace runs.",
        moves: &[
            "Place a card one rank lower on any suit; Kings can only go into empty columns.",
            "Move an exposed descending group without regard to suit.",
            "Any movable card or group may go into a gap. Turn up hidden cards left uncovered.",
            "A complete King-to-Ace run in one suit clears automatically.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["runs", "two decks", "stock rows"],
    navigation: Navigation::Piles,
});
