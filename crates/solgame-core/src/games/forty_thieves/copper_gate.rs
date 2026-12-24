use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Link, MaxRun};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("copper-gate", "Copper Gate", None);
pub const COPPER_GATE: &str = IDENTITY.key;

pub fn copper_gate() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            cells: 0,
            build: Link::DOWN_ALTERNATING,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [4; 10],
            visible: 4,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, copper_gate, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Move alternating runs and open gates for Kings.",
        layout: "Deal four face-up cards to each of ten columns and leave the other 64 in the stock.",
        tip: "Clear a column when a King is ready to lead a new run.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "alternating", "kings", "one pass"],
    navigation: Navigation::Piles,
});
