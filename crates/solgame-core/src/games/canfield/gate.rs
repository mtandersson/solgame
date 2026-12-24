use crate::games::klondike::table::{with_reserves, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gate", "Gate", None);

pub fn gate() -> Arc<GameSpec> {
    gate_posts(IDENTITY, 8)
}

/// Columns between two reserves, which fill every gap.
pub(super) fn gate_posts(identity: BuiltinIdentity, columns: u8) -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau, Waste};
    let feed = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(0),
    };
    let mut spec = Table {
        opening: vec![DealStep::OneEach {
            role: Tableau,
            face_up: true,
        }],
        empty: EmptyAccepts::Any,
        ..Table::new(1, columns, feed)
    }
    .spec(identity);
    with_reserves(&mut spec, 2, 5);
    spec.refill = Some(RefillRule {
        count: 1,
        from: Reserve,
        to: Tableau,
        fallback: Some(Waste),
    });
    for zone in &mut spec.zones {
        match zone.role {
            Tableau => zone.grid.0 += 1,
            Reserve => zone.grid.0 *= columns + 1,
            Foundation => zone.grid.0 = zone.grid.0 + columns - 5,
            _ => {}
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gate, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Eight rails between two gate posts, which fill every gap.",
        layout: "Two reserves, the gate posts, hold five open cards each. Eight columns between them start with one open card, and the other 34 cards are the stock.",
        tip: "Every gap takes a card from the fuller post. Empty columns early to get at the cards below.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two reserves", "automatic refill", "single pass"],
    navigation: Navigation::Piles,
});
