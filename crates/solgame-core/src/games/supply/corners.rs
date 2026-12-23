use std::sync::Arc;

use super::four_seasons::four_seasons;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameId, GameSpec, RankStep, Redeals, RefillRule, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("corners", "Corners", None);

pub fn corners() -> Arc<GameSpec> {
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
    // The cross only stores cards.
    spec.rules
        .retain(|rule| (rule.from, rule.to) != (Tableau, Tableau));
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Tableau) {
        rule.onto.rank = RankStep::Never;
    }
    spec.stock.as_mut().expect("a stock").redeals = Redeals::Limited(2);
    spec.validate().expect("built-in Corners rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, corners, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 128 }), ..DesktopProfile::DEFAULT },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Czarina without building, but three times through the stock.",
        layout: "Five columns with one open card each form a cross. One card starts its foundation in a corner, and the other 46 cards are the stock.",
        tip: "Play home every card you can before you turn the next. The waste keeps its order each time you turn it over.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["no building", "two redeals", "automatic refill"],
    navigation: Navigation::Piles,
});
