use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gold-rush", "Gold Rush", None);

pub fn gold_rush() -> Arc<GameSpec> {
    Table {
        takeback: true,
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::OneFewerEachPass,
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    gold_rush,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::SevenSuited),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Klondike,
        rules: RuleText {
            summary: "Klondike in three passes: by threes, by twos and one card at a time.",
            layout: "Seven columns hold one to seven cards with the last one open. The other 24 cards are the stock.",
            tip: "The last pass shows every card, so take from the first two only what helps the columns.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["draw three", "three passes"],
        navigation: Navigation::Piles,
    },
);
