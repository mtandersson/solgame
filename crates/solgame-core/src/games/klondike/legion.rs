use super::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("legion", "Legion", None);

pub fn legion() -> Arc<GameSpec> {
    // The columns grow by a hidden row and an open one, two columns shorter each time.
    let mut opening = vec![DealStep::OneEach {
        role: ZoneRole::Tableau,
        face_up: true,
    }];
    for inset in 1..4 {
        opening.extend([0, 1].map(|face_up_tail| {
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: (0..8)
                    .map(|column| u8::from((inset..8 - inset).contains(&column)))
                    .collect(),
                face_up_tail,
            }
        }));
    }
    Table {
        opening,
        takeback: true,
        ..Table::new(
            1,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, legion, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike in the shape of a hill, one pass only.",
        layout: "Eight columns hold 1, 3, 5, 7, 7, 5, 3 and 1 cards. Every other card is open, beginning with the last. The other 20 cards are the stock.",
        tip: "Half of the columns are visible. Plan for the open cards that lie under the hidden ones.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["alternating colours", "partly open", "one pass"],
    navigation: Navigation::Piles,
});
