use std::sync::Arc;

use super::builders::{builds, checked, suited, ANY};
use super::waste_heaps::{both_ways, heaps};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, RankStep, Redeals, RefillRule, StockPolicy, ZoneRole,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("colorado", "Colorado", None);

pub fn colorado() -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau, Waste};
    let mut spec = heaps(IDENTITY, 2, 20, suited(RankStep::Ascending));
    both_ways(&mut spec);
    for (i, heap) in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == Tableau)
        .enumerate()
    {
        heap.grid = (i as u8 % 10, 1 + i as u8 / 10);
    }
    spec.deal[0] = DealStep::OneEach {
        role: Tableau,
        face_up: true,
    };
    spec.rules.retain(|rule| rule.to != Tableau);
    spec.rules
        .extend(builds([Waste], Tableau, ANY, EmptyAccepts::None));
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(0),
    });
    spec.refill = Some(RefillRule {
        count: 1,
        from: Waste,
        to: Tableau,
        fallback: Some(Stock),
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, colorado, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Twenty heaps, and foundations that go both up and down.",
        layout: "Twenty heaps in two rows start with one open card each. The other 84 cards are the stock, and the foundations start empty.",
        tip: "Put a card on one that must leave later, such as a Six on a Seven for the foundations that go up.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "twenty heaps", "up and down"],
    navigation: Navigation::Piles,
});
