use std::sync::Arc;

use super::table::{Table, ALL_TO_COLUMNS, SAME_SUIT, UP_SUITED_WRAP};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("penguin", "Penguin", None);
pub const PENGUIN: &str = IDENTITY.key;

pub fn penguin() -> Arc<GameSpec> {
    use ZoneRole::Foundation;
    Table {
        build: Link {
            rank: RankStep::DescendingWrap,
            ..SAME_SUIT
        },
        max_run: MaxRun::Unlimited,
        empty: EmptyAccepts::BelowFoundationBase,
        deal: vec![
            DealStep::MatesOfNextCardToSuitPiles { role: Foundation },
            ALL_TO_COLUMNS,
        ],
        home_link: UP_SUITED_WRAP,
        home_empty: EmptyAccepts::SharedFoundationBase,
        ..Table::new(1, 7, 7)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, penguin, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Free the first card of the deal, the last of its rank, from under a whole column.",
        layout: "The first card dealt lies at the bottom of the first column. The other three cards of its rank start their homes. The remaining 48 cards fill seven open columns of seven, and the seven cells start empty.",
        tip: "The fourth home cannot start until the first column is cleared, so work on that one first.",
        objective: "Build four suited foundations up from the rank of the first card, going from King to Ace, until each holds 13 cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["same suit", "free runs", "seven cells"],
    navigation: Navigation::Piles,
});
