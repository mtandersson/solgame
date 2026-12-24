use super::table::{equal, with_cells, Feed, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cascade", "Cascade", None);

pub fn cascade() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(7, 5, 5),
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    with_cells(&mut spec, 2, 1);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Foundation {
            zone.fixed_suit = None;
        }
    }
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto = Link {
                rank: RankStep::Ascending,
                ..ALTERNATING
            };
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cascade, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Red on black everywhere, on the foundations too.",
        layout: "Seven columns of five open cards. The two cells start empty, and the other 17 cards are the stock.",
        tip: "A card has two foundations that may take it. Choose the one whose next card you can reach.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["single cards", "alternating foundations", "two cells"],
    navigation: Navigation::Piles,
});
