use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("twin-falls", "Twin Falls", None);
pub const TWIN_FALLS: &str = IDENTITY.key;

pub fn twin_falls() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        IDENTITY,
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 4, 3, 2, 1, 2],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, twin_falls, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up or down by matching colour. Move ordered runs.",
        layout: "2 holding cells. Deal across ten columns (1, 2, 3, 4, 5, 4, 3, 2, 1, 2 cards). Expose up to 2 per column.",
        stock: "Stock fills gaps automatically. Draw 3 at a time from 25 cards. One redeal.",
        tip: "Clear two columns in succession to change the next three-card draw.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build up or down by matching colour.",
            "Move ordered runs. Any card can lead into a space.",
            "Stock fills gaps first. Park a column or waste card in a cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by matching colour", "runs", "draw 3"],
    navigation: Navigation::Piles,
});
