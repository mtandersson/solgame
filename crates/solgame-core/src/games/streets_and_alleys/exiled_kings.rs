use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, ZoneRole};
use crate::games::freecell::table::{Table, ANY_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("exiled-kings", "Exiled Kings", None);

pub fn exiled_kings() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    Table {
        build: ANY_SUIT,
        deal: vec![
            DealStep::RankToSuitPiles {
                role: Foundation,
                rank: Rank::Ace,
            },
            DealStep::RoundRobinWithFoundationPromotions { role: Tableau },
        ],
        empty: EmptyAccepts::Rank(Rank::King),
        max_run: MaxRun::One,
        ..Table::new(1, 8, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, exiled_kings, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Citadel where only Kings may fill a gap.",
        layout: "Four Aces start the foundations. The other cards are dealt to eight columns, and each card that fits a foundation goes there instead.",
        stock: "All cards are dealt; there is no stock.",
        tip: "The deal has already played some cards home. See which suit got furthest and follow it up.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Build columns down one rank at a time, whatever the suits.",
            "Move single cards only, never a run.",
            "Only a King fills an empty column.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["kings only", "aces dealt", "single cards"],
    navigation: Navigation::Piles,
});
