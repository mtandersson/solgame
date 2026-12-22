use std::sync::Arc;

use super::builders::{finish_variant, variant};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::{DealStep, GameSpec, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("will-o-the-wisp", "Will o’ the Wisp", None);
pub const WILL_O_THE_WISP: &str = IDENTITY.key;

pub fn will_o_the_wisp() -> Arc<GameSpec> {
    let mut spec = variant(SpiderProfile::Spiderette, IDENTITY);
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![3; 7],
        face_up_tail: 1,
    };
    finish_variant(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, will_o_the_wisp, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenRuns),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Make four suited runs from seven equally deep columns.",
        layout: "Start with one deck; each column gets two face-down cards and one face-up card. There are 31 cards in stock.",
        stock: "Each column must hold a card to deal. Add four full rows of seven, then the final three cards on the left. No redeal.",
        tip: "With a short opening in every column, clearing one early gives you space to sort groups.",
        objective: "Clear four suited King-to-Ace runs.",
        moves: &[
            "Place a card one rank lower on any suit; Kings can only go into empty columns.",
            "Move a single card or an exposed descending group of one suit.",
            "You can move a mixed descending sequence when enough spare empty columns are available.",
            "Any movable card or group may go into a gap. Turn up hidden cards left uncovered.",
            "A complete King-to-Ace run in one suit clears automatically.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["runs", "one deck", "stock rows"],
    navigation: Navigation::Piles,
});
