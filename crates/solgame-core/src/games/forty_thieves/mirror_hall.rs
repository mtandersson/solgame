use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("mirror-hall", "Mirror Hall", None);
pub const MIRROR_HALL: &str = IDENTITY.key;

pub fn mirror_hall() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [6, 6, 6, 4, 4, 4, 4, 6, 6, 6],
            visible: 3,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, mirror_hall, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build up by alternating colour. Move ordered runs.",
        layout: "Deal across ten columns (6, 6, 6, 4, 4, 4, 4, 6, 6, 6 cards). Expose up to 3 per column.",
        stock: "Draw 3 at a time from 52 cards. One redeal.",
        tip: "Build upward in alternating colours to expose the Kings for the descending foundations.",
        objective: "Build eight suited foundations from King down to Ace.",
        moves: &[
            "Build up by alternating colour.",
            "Move ordered runs. Aces lead into spaces.",
            "Draw 3 at a time from 52 cards. One redeal.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "by alternating colour", "runs", "draw 3"],
    navigation: Navigation::Piles,
});
