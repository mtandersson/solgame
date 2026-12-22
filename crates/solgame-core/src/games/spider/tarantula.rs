use std::sync::Arc;

use super::builders::{finish_variant, variant};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::{ColourRule, GameSpec, MaxRun, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("tarantula", "Tarantula", None);
pub const TARANTULA: &str = IDENTITY.key;

pub fn tarantula() -> Arc<GameSpec> {
    let mut spec = variant(SpiderProfile::FourSuit, IDENTITY);
    let transfer = &mut spec.rules[0];
    transfer.max_run = MaxRun::Unlimited;
    transfer.run.colour = ColourRule::Same;
    transfer.run.suit = SuitRule::Any;
    finish_variant(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tarantula, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Spider,
    rules: RuleText {
        summary: "Carry descending runs in one colour even when both suits appear.",
        layout: "Two decks form four columns of six cards and six columns of five. Each initially shows just its top card.",
        stock: "Deal one card onto each column when all ten are occupied. There are 50 stock cards and no redeals.",
        tip: "A mixed red or black group moves easily, but sort it by suit before completing the run.",
        objective: "Clear eight suited King-to-Ace runs.",
        moves: &[
            "Place a card one rank lower on any suit; Kings can only go into empty columns.",
            "Move an exposed descending group if every card in it is red, or every card is black.",
            "Any movable card or group may go into a gap. Turn up hidden cards left uncovered.",
            "A complete King-to-Ace run in one suit clears automatically.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["runs", "two decks", "stock rows"],
    navigation: Navigation::Piles,
});
