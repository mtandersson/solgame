use std::sync::Arc;

use super::fourteen_out::fourteen_out;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameId, GameSpec, Layout, ZoneRole, ZoneSpec};
use crate::games::large::{columns, finish};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("triple-fourteens", "Triple Fourteens", None);

pub fn triple_fourteens() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(fourteen_out());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.decks = 3;
    spec.zones.retain(|zone| zone.role != ZoneRole::Tableau);
    spec.zones.extend((0..24).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i % 12, 1 + i / 12),
        )
    }));
    spec.deal = vec![columns([vec![7; 12], vec![6; 12]].concat(), 7)];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_fourteens, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Fourteen Out with three decks: clear 24 piles in pairs that add up to 14.",
        layout: "Two rows of twelve open piles, seven cards deep in the first row and six in the second.",
        stock: "Every card is dealt face up at the start; there is no stock.",
        tip: "Work down the piles evenly, so that a rank is not left at the bottom of several piles at once.",
        objective: "Remove all 156 cards in 78 pairs.",
        moves: &[
            "Remove two cards at the ends of different piles when their ranks add up to 14.",
            "Ace counts as 1, Jack as 11, Queen as 12 and King as 13, so two Sevens also make a pair.",
            "An empty pile stays empty.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "pairs", "sum 14", "all visible"],
    navigation: Navigation::Piles,
});
