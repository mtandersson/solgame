use std::sync::Arc;

use super::four_seasons::four_seasons;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameId, GameSpec, RefillRule, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("czarina", "Czarina", None);

pub fn czarina() -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau, Waste};
    let mut game = four_seasons();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.deal
        .retain(|step| !matches!(step, DealStep::OneEach { role: Waste, .. }));
    spec.refill = Some(RefillRule {
        count: 1,
        from: Stock,
        to: Tableau,
        fallback: None,
    });
    spec.validate().expect("built-in Czarina rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, czarina, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 128 }), ..DesktopProfile::DEFAULT },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Four Seasons with gaps that the stock fills at once.",
        layout: "Five columns with one open card each form a cross. One card starts its foundation in a corner, and the other 46 cards are the stock.",
        tip: "A gap costs you a choice but shows a new card. Empty a pile when the waste has nothing to offer.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundation building", "single cards", "automatic refill"],
    navigation: Navigation::Piles,
});
