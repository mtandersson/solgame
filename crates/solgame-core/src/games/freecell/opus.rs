use std::sync::Arc;

use super::table::{Table, ALL_TO_COLUMNS, SAME_SUIT, UP_SUITED_WRAP};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("opus", "Opus", None);
pub const OPUS: &str = IDENTITY.key;

pub fn opus() -> Arc<GameSpec> {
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
        ..Table::new(1, 7, 5)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, opus, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Penguin with two cells fewer.",
        layout: "The first card dealt lies at the bottom of the first column. The other three cards of its rank start their homes. The remaining 48 cards fill seven open columns of seven, and the five cells start empty.",
        tip: "Five cells go fast. Fill them only with cards that a column or home will take soon.",
        objective: "Build four suited foundations up from the rank of the first card, going from King to Ace, until each holds 13 cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["same suit", "free runs", "five cells"],
    navigation: Navigation::Piles,
});
