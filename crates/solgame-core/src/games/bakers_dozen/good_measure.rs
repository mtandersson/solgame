use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, ZoneRole};
use crate::games::freecell::cell_builders::finish;
use crate::games::freecell::table::{Table, ANY_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("good-measure", "Good Measure", None);

pub fn good_measure() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = Table {
        build: ANY_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        deal: vec![
            DealStep::RanksToPiles {
                role: Foundation,
                ranks: vec![Rank::Ace; 2],
            },
            DealStep::Heights {
                role: Tableau,
                heights: vec![5; 10],
                face_up_tail: 5,
            },
            DealStep::StableRankFirst {
                role: Tableau,
                rank: Rank::King,
            },
        ],
        ..Table::new(1, 10, 0)
    }
    .spec(IDENTITY);
    // The two Aces may be of any suit.
    for zone in &mut spec.zones {
        zone.fixed_suit = None;
    }
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, good_measure, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Baker’s Dozen with ten columns of five.",
        layout: "Two Aces start the foundations. Ten columns hold five open cards each, with every King moved to the bottom of its column.",
        stock: "All cards are dealt; there is no stock.",
        tip: "An empty column stays empty, so clear one only when its cards are of more use elsewhere.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Build columns down one rank at a time, whatever the suits.",
            "Move single cards only, never a run.",
            "Empty columns are not filled.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["ten columns", "kings at the bottom", "single cards"],
    navigation: Navigation::Piles,
});
