use crate::games::klondike::table::{with_reserves, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("duke", "Duke", None);

pub fn duke() -> Arc<GameSpec> {
    let feed = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(2),
    };
    let mut spec = Table {
        opening: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        }],
        empty: EmptyAccepts::Any,
        ..Table::new(1, 4, feed)
    }
    .spec(IDENTITY);
    with_reserves(&mut spec, 4, 3);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Tableau {
            zone.grid.0 += 5;
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, duke, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Canfield from the Ace, with the reserve spread over four open piles.",
        layout: "Four reserves hold three open cards each and four columns start with one open card. The other 36 cards are the stock.",
        tip: "Empty columns are not refilled for you, so use them to dig out the reserves.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["four reserves", "draw one", "two redeals"],
    navigation: Navigation::Piles,
});
