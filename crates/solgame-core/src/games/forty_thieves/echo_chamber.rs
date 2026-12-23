use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("echo-chamber", "Echo Chamber", None);
pub const ECHO_CHAMBER: &str = IDENTITY.key;

pub fn echo_chamber() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        IDENTITY,
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::One,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [5, 4, 3, 2, 1, 1, 2, 3, 4, 5],
            visible: 5,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, echo_chamber, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build down (King on Ace allowed) by matching colour. Move single cards.",
        layout: "1 holding cell. Deal across ten columns (5, 4, 3, 2, 1, 1, 2, 3, 4, 5 cards). All face up.",
        stock: "Waste fills gaps automatically. Draw 1 at a time from 22 cards. No redeals.",
        tip: "Time the refill to put a King into a gap without spending your one cell.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down (King on Ace allowed) by matching colour.",
            "Move single cards. Kings lead into spaces.",
            "Waste fills gaps first. Park a column or waste card in a cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by matching colour", "single card", "draw 1"],
    navigation: Navigation::Piles,
});
