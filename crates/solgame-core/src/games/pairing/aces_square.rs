use std::sync::Arc;

use super::grid_builders::{checked, grid};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch, PairReach, RefillRule, SingleRemoval, WinRule, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("aces-square", "Aces Square", None);
pub const ACES_SQUARE: &str = IDENTITY.key;

pub fn aces_square() -> Arc<GameSpec> {
    let mut spec = grid(
        IDENTITY,
        16,
        4,
        PairMatch::SameSuitNonAce,
        PairReach::RowOrColumn,
        SingleRemoval::Never,
    );
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    spec.win = WinRule::CountIn {
        role: ZoneRole::Discard,
        count: 48,
    };
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, aces_square, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Match non-Aces of the same suit in a shared row or column.",
        layout: "Sixteen open cards fill a four-by-four grid; the other thirty-six start in stock.",
        stock: "The stock fills the exact two spaces just cleared, in reading order. There is no manual draw or redeal.",
        tip: "A match can span a gap or another card as long as it stays in one row or column.",
        objective: "Discard forty-eight cards, leaving just the four Aces.",
        moves: &[
            "Select or drag together two non-Aces of the same suit in the same row or column.",
            "Diagonals do not count and Aces stay on the grid.",
            "Once the stock is empty, the gaps stay where they are.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["same suit", "pairing grid", "automatic refill"],
    navigation: Navigation::Piles,
});
