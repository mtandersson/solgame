use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("silk-road", "Silk Road", None);
pub const SILK_ROAD: &str = IDENTITY.key;

pub fn silk_road() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [4, 4, 4, 4, 4, 4, 4, 4, 4, 4],
            visible: 4,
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
    silk_road,
    CatalogDetails {
        desktop: DesktopProfile::DEFAULT,
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Also called Josephine. Build down in suit and move ordered runs.",
            layout: "Deal across ten columns (4, 4, 4, 4, 4, 4, 4, 4, 4, 4 cards). All face up.",
            stock: "Draw 1 at a time from 64 cards. No redeals.",
            tip: "Save a space to separate two runs of different suits.",
            objective: "Build eight suited foundations from Ace up to King.",
            moves: &[
                "Build down in suit.",
                "Move ordered runs. Any card can lead into a space.",
                "Draw 1 at a time from 64 cards. No redeals.",
                "Build foundations by suit from Ace up to King.",
            ],
        },
        difficulty: Difficulty::Hard,
        tags: &["two decks", "in suit", "runs", "draw 1"],
        navigation: Navigation::Piles,
    },
)
.also_called(&["Josephine"]);
