use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("moon-ladder", "Moon Ladder", None);
pub const MOON_LADDER: &str = IDENTITY.key;

pub fn moon_ladder() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [5, 4, 3, 2, 2, 3, 4, 5, 6, 6],
            visible: 2,
            supply: Supply::Waste {
                draw: 2,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, moon_ladder, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build up by matching colour. Move ordered runs.",
        layout: "Deal across ten columns (5, 4, 3, 2, 2, 3, 4, 5, 6, 6 cards). Expose up to 2 per column.",
        stock: "Draw 2 at a time from 64 cards. One redeal.",
        tip: "Reserve an Ace for the first space. Reveal the deepest stacks early.",
        objective: "Build eight suited foundations from King down to Ace.",
        moves: &[
            "Build up by matching colour.",
            "Move ordered runs. Aces lead into spaces.",
            "Draw 2 at a time from 64 cards. One redeal.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "by matching colour", "runs", "draw 2"],
    navigation: Navigation::Piles,
});
