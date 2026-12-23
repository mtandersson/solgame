use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("thieves-rush", "Thieves Rush", None);

pub fn thieves_rush() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 4, 4),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            10,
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
    thieves_rush,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::WideStock(10)),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Forty Thieves in three passes: by threes, by twos and one card at a time.",
            layout: "Ten columns hold four open cards each. The other 64 cards are the stock.",
            tip: "Clear a column during the first pass; the later ones bring more cards than the columns can take.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["two decks", "same suit", "three passes"],
        navigation: Navigation::Piles,
    },
);
