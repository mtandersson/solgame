use std::sync::Arc;

use super::auld_lang_syne::auld_lang_syne;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::games::large::{enlarge, finish, REST};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("leap-year", "Leap Year", None);

/// Sixteen homes, one per Ace. Politaire lists four, which could take only 52 of the
/// 208 cards; with sixteen the stock also divides into whole rows.
pub fn leap_year() -> Arc<GameSpec> {
    let mut spec = enlarge(auld_lang_syne(), IDENTITY, 4, 8);
    spec.deal = vec![
        DealStep::RanksToPiles {
            role: ZoneRole::Foundation,
            ranks: vec![Rank::Ace; 16],
        },
        DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        },
        REST,
    ];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, leap_year, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Auld Lang Syne with four decks: send cards home before the next row covers them.",
        layout: "The sixteen Aces start the foundations. Eight piles start with one open card each, and the other 184 cards form the stock.",
        stock: "The stock deals one open card onto each of the eight piles. There are 23 rows and no redeal.",
        tip: "When two piles show the same rank, play the one that covers the more useful card.",
        objective: "Build all sixteen foundations up to King.",
        moves: &[
            "Build the foundations up by rank. Suits do not matter.",
            "Only the last card of a pile can go home.",
            "Cards never move between piles, and an empty pile waits for the next row.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "rank-only homes", "no tableau building"],
    navigation: Navigation::Piles,
});
