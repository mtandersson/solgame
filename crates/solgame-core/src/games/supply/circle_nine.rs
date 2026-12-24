use super::builders::up;
use super::waste_heaps::{heaps, one_home, UP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("circle-nine", "Circle Nine", None);

pub fn circle_nine() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Tableau, Waste};
    let mut spec = heaps(IDENTITY, 1, 9, UP);
    one_home(&mut spec);
    spec.deal.insert(0, up(Foundation));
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
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, circle_nine, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Nine heaps that never stay empty around one foundation for all 52 cards.",
        layout: "One card starts the foundation. Nine heaps get one open card each, one open card lies on the waste, and the other 41 are the stock.",
        tip: "Put cards on heaps so that they come off in order, the next rank on top.",
        objective: "Build a single foundation of 52 cards up by one rank at a time, whatever the suits. An Ace goes on a King. The first card is dealt.",
        moves: &[
            "Put the card on the waste on any heap, whatever its rank and suit, or on the foundation.",
            "The last card of a heap can only go to the foundation.",
            "An empty heap is filled at once with the card on the waste, or with the next card of the stock if there is none.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["one foundation", "nine heaps", "automatic refill"],
    navigation: Navigation::Piles,
});
