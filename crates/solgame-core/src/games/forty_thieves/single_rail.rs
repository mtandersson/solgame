use std::sync::Arc;

use super::builders::open_stock_runs;
use crate::engine::registry::{
    BoardProfile, Definition, DesktopProfile, Difficulty, Family, Grid, Metadata, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, DealStep, GameSpec, MaxRun, MoveRule, Redeals, ZoneRole};

pub const SINGLE_RAIL: &str = "single-rail";

pub fn single_rail() -> Arc<GameSpec> {
    let mut game = open_stock_runs(
        SINGLE_RAIL,
        "Single Rail",
        (4, 1),
        1,
        ColourRule::Any,
        Redeals::Limited(0),
    );
    let spec = Arc::make_mut(&mut game);
    use ZoneRole::{Foundation, Tableau, Waste};
    spec.deal.insert(
        1,
        DealStep::OneEach {
            role: Waste,
            face_up: true,
        },
    );
    let takeback = spec
        .rules
        .iter()
        .find(|r| r.from == Tableau && r.to == Tableau)
        .expect("stock family tableau rule");
    spec.rules.push(MoveRule {
        from: Foundation,
        max_run: MaxRun::One,
        ..*takeback
    });
    spec.validate().expect("valid Single Rail");
    game
}

pub(crate) const DEFINITION: Definition = Definition::new(SINGLE_RAIL, single_rail, Metadata {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    name: "Single Rail",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down by rank on four columns.",
        layout: "Four columns start with one open card each; the waste already holds one card.",
        stock: "Draw one card at a time from the 47 stock cards. There is no redeal.",
        tip: "Keep a vacancy free for the next waste card or a descending run.",
        objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
        moves: &[
            "Move one top card or a descending run onto the next higher rank, regardless of suit and colour.",
            "Any single playable card or valid run fills a vacancy. Only the top waste card can move.",
            "Build suited homes from Ace. A foundation top can return to a legal column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["packed runs", "foundation building"],
    navigation: Navigation::Piles,
});
