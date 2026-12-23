use std::sync::Arc;

use super::builders::{
    aces_home, builds, checked, game, homes, piles, stock_rest, suited, supply, up, ANY,
};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, FOUNDATIONS,
};
use crate::engine::{EmptyAccepts, GameSpec, Link, RankStep, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("carpet", "Carpet", None);
pub const CARPET: &str = IDENTITY.key;

pub fn carpet() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Waste};
    let mut spec = game(IDENTITY, 1);
    spec.zones = supply((0, 0), (0, 1));
    spec.zones
        .extend(homes([(1, 1), (7, 1), (1, 2), (7, 2)], true));
    spec.zones.extend(piles(
        Reserve,
        "carpet",
        (0..4).flat_map(|row| (2..7).map(move |col| (col, row))),
        Some(1),
    ));
    spec.deal = vec![aces_home(true), up(Reserve), up(Waste), stock_rest()];
    spec.rules = builds(
        [Reserve, Waste],
        Foundation,
        suited(RankStep::Ascending),
        EmptyAccepts::Rank(Rank::Ace),
    );
    spec.rules.extend(builds(
        [Waste],
        Reserve,
        Link {
            rank: RankStep::Never,
            ..ANY
        },
        EmptyAccepts::Any,
    ));
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, carpet, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Use twenty single-card pockets to uncover cards for the foundations.",
        layout: "Four Aces start at home, twenty open cards make a four-by-five carpet, and the waste starts with one card.",
        stock: "Draw one card to the waste. There is no redeal.",
        tip: "A hole stays open until you choose to repair it with the waste card.",
        objective: FOUNDATIONS,
        moves: &[
            "Play a reserve card or the waste top to its suited foundation.",
            "Put the waste top in any empty reserve position. There is no building, no reserve-to-reserve move and no automatic refill.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["reserve grid", "single cards", "manual refill"],
    navigation: Navigation::Piles,
});
