use std::sync::Arc;

use super::monte_carlo::monte_carlo;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{CompactionTrigger, GameId, GameSpec, PairReach};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simple-carlo", "Simple Carlo", None);
pub const SIMPLE_CARLO: &str = IDENTITY.key;

pub fn simple_carlo() -> Arc<GameSpec> {
    let mut game = monte_carlo();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.pair.as_mut().expect("Monte Carlo pairs").reach = PairReach::Any;
    spec.compaction
        .as_mut()
        .expect("Monte Carlo compacts")
        .trigger = CompactionTrigger::AfterRemoval;
    spec.validate().expect("valid Simple Carlo");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, simple_carlo, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::FiveByFive), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pair equal ranks anywhere on the board.",
        layout: "Twenty-five open cards form a five-by-five grid; twenty-seven more are in stock.",
        stock: "After each pair, the remaining cards slide forward in reading order and stock cards fill the trailing spaces automatically.",
        tip: "There is no need to wait for matching cards to touch.",
        objective: "Discard all 52 cards in matching pairs.",
        moves: &[
            "Select or drag together two different cards of the same rank, regardless of location or suit.",
            "The grid keeps sliding forward after the stock empties. There is no separate Fill action or redeal.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["equal ranks", "grid", "pairs"],
    navigation: Navigation::Piles,
});
