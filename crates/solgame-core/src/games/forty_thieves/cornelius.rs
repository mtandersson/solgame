use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Link, MaxRun, RankStep, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT, KINGS_ONLY, SAME_SUIT};

/// Whatever lies on a card moves with it.
const LOOSE: Link = Link {
    rank: RankStep::Any,
    ..ANY_SUIT
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cornelius", "Cornelius", None);

pub fn cornelius() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 4, 4),
        onto: SAME_SUIT,
        run: LOOSE,
        max_run: MaxRun::Unlimited,
        empty: KINGS_ONLY,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(1),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cornelius, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Forty Thieves crossed with Yukon: buried cards move with everything on top of them.",
        layout: "Ten columns hold four open cards each. The other 64 cards are the stock.",
        tip: "Any card can move if its neighbour is in sight. Dig out the Aces and Twos first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "same suit", "loose groups", "one redeal"],
    navigation: Navigation::Piles,
});
