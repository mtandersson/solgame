use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("turning-mill", "Turning Mill", None);
pub const TURNING_MILL: &str = IDENTITY.key;

pub fn turning_mill() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        IDENTITY,
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [3, 2, 1, 2, 3, 4, 5, 4, 3, 2],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, turning_mill, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build down (King on Ace allowed) regardless of suit. Move single cards.",
        layout: "4 holding cells. Deal across ten columns (3, 2, 1, 2, 3, 4, 5, 4, 3, 2 cards). Expose up to 1 per column.",
        tip: "Keep cells empty near the end. Columns close once the stock runs dry.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "regardless of suit", "single card", "draw 1"],
    navigation: Navigation::Piles,
});
