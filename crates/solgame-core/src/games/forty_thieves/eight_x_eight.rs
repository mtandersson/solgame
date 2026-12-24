use super::builders::open_stock_runs;
use crate::games::prelude::*;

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

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    eight_x_eight,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::EightCompact),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Build down with alternating colours across eight columns.",
            layout: "Eight open columns of eight cards. The waste starts empty.",
            tip: "Use a vacant column to move a long run out of the way.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["packed runs", "foundation building"],
        navigation: Navigation::Piles,
    },
);
