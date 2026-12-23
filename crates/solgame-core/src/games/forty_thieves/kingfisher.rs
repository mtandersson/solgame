use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kingfisher", "Kingfisher", None);
pub const KINGFISHER: &str = IDENTITY.key;

pub fn kingfisher() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [4, 3, 2, 1, 2, 2, 1, 2, 3, 4],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kingfisher, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up in suit. Move ordered runs.",
        layout: "1 holding cell. Deal across ten columns (4, 3, 2, 1, 2, 2, 1, 2, 3, 4 cards). Expose up to 1 per column.",
        stock: "Draw 1 at a time from 28 cards. One redeal.",
        tip: "Keep the lone cell free for a King buried beneath a low card.",
        objective: "Build four suited foundations from King down to Ace.",
        moves: &[
            "Build up in suit.",
            "Move ordered runs. Aces lead into spaces.",
            "Park a column or waste card in a free cell. Draw 1 at a time from 28 cards. One redeal.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "in suit", "runs", "draw 1"],
    navigation: Navigation::Piles,
});
