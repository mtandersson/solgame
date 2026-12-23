use std::sync::Arc;

use super::builders::open_stock_runs;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{ColourRule, GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eight-x-eight", "8 × 8", None);
pub const EIGHT_X_EIGHT: &str = IDENTITY.key;

pub fn eight_x_eight() -> Arc<GameSpec> {
    open_stock_runs(
        IDENTITY,
        (8, 8),
        2,
        ColourRule::Alternating,
        Redeals::Unlimited,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eight_x_eight, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::EightCompact), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build down with alternating colours across eight columns.",
        layout: "Eight open columns of eight cards. The waste starts empty.",
        stock: "Draw one at a time from the 40 stock cards. The waste may be recycled without limit.",
        tip: "Use a vacant column to move a long run out of the way.",
        objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
        moves: &[
            "Move a top card or a descending alternating-colour sequence onto the next higher rank of the opposite colour.",
            "Any single playable card or valid run can fill a vacancy. Only the top waste card can move.",
            "Build each home in suit from Ace. Foundation cards stay where they are.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["packed runs", "foundation building"],
    navigation: Navigation::Piles,
});
