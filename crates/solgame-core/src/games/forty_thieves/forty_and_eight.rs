use std::sync::Arc;

use super::builders::base;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{DealStep, GameSpec, Redeals, StockPolicy, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("forty-and-eight", "Forty and Eight", None);
pub const FORTY_AND_EIGHT: &str = IDENTITY.key;

pub fn forty_and_eight() -> Arc<GameSpec> {
    let mut spec = base(IDENTITY.key, IDENTITY.title);
    spec.zones
        .retain(|zone| zone.role != ZoneRole::Tableau || zone.grid.0 < 8);
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![5; 8],
        face_up_tail: 5,
    };
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(1),
    });
    spec.validate()
        .expect("built-in Forty and Eight rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, forty_and_eight, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::EightCompact),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build suited foundations with eight open columns and one stock recycle.",
        layout: "Two decks supply eight columns of five open cards each. The 64 undealt cards become the stock.",
        stock: "Draw one to the waste each time. You can turn the waste back into the stock once.",
        tip: "Keep available low cards accessible so you can bring both foundations of the same suit into play.",
        objective: "Complete eight suited foundations from Ace through King.",
        moves: &[
            "Move one top card at a time from the tableau or waste.",
            "Build a column downward in its current suit. An empty column can start with any single card.",
            "Aces start separate foundations. Each pile continues upward in the suit of its own Ace.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "same suit", "single cards", "one redeal"],
    navigation: Navigation::Piles,
});
