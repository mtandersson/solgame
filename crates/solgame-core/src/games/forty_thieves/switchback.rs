use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("switchback", "Switchback", None);
pub const SWITCHBACK: &str = IDENTITY.key;

pub fn switchback() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [2, 3, 4, 5, 6, 6, 5, 4, 3, 2],
            visible: 6,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    switchback,
    CatalogDetails {
        desktop: DesktopProfile::DEFAULT,
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Build up or down by alternating colour. Move single cards.",
            layout: "Deal across ten columns (2, 3, 4, 5, 6, 6, 5, 4, 3, 2 cards). All face up.",
            stock: "Draw 1 at a time from 64 cards. No redeals.",
            tip: "Use a higher card as a bridge to uncover a lower one.",
            objective: "Build eight suited foundations from Ace up to King.",
            moves: &[
                "Build up or down by alternating colour.",
                "Move single cards. Any card can lead into a space.",
                "Draw 1 at a time from 64 cards. No redeals.",
                "Build foundations by suit from Ace up to King.",
            ],
        },
        difficulty: Difficulty::Hard,
        tags: &[
            "two decks",
            "by alternating colour",
            "single card",
            "draw 1",
        ],
        navigation: Navigation::Piles,
    },
);
