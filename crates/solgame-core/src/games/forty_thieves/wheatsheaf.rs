use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Link, MaxRun, RankStep, Redeals};
use crate::games::klondike::table::{equal, half_go_down, validated, Feed, Table, SAME_SUIT};

/// One rank up or down in the same suit.
const UP_OR_DOWN: Link = Link {
    rank: RankStep::Adjacent,
    ..SAME_SUIT
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wheatsheaf", "Wheatsheaf", None);

pub fn wheatsheaf() -> Arc<GameSpec> {
    let table = Table {
        opening: equal(8, 1, 1),
        onto: UP_OR_DOWN,
        run: UP_OR_DOWN,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        refill: true,
        ..Table::new(
            2,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    half_go_down(&mut spec);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wheatsheaf, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Congress with foundations that go both ways.",
        layout: "Eight columns hold one open card each. The other 96 cards are the stock.",
        tip: "Where two foundations of a suit meet, either can take the next card. Choose the one that frees more.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up or down", "automatic refill", "no redeal"],
    navigation: Navigation::Piles,
});
