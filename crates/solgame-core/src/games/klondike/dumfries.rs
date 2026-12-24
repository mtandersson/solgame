use super::table::{equal, Feed, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dumfries", "Dumfries", None);

pub fn dumfries() -> Arc<GameSpec> {
    equal_or_lower(IDENTITY, 8)
}

/// Single cards and whole columns build on an equal or the next higher card of
/// the other colour. The next card of the stock turns up as soon as the last one
/// is played.
pub(super) fn equal_or_lower(identity: BuiltinIdentity, columns: u8) -> Arc<GameSpec> {
    let onto = Link {
        rank: RankStep::EqualOrDescending,
        ..ALTERNATING
    };
    let mut spec = Table {
        opening: [
            equal(columns, 1, 1),
            vec![DealStep::OneEach {
                role: ZoneRole::Waste,
                face_up: true,
            }],
        ]
        .concat(),
        onto,
        run: onto,
        max_run: MaxRun::OneOrWholeRun,
        empty: EmptyAccepts::Any,
        ..Table::new(
            1,
            columns,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(identity);
    spec.stock = None;
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Waste {
            zone.layout = Layout::Pile;
            zone.capacity = Some(1);
        }
    }
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Stock,
        to: ZoneRole::Waste,
        fallback: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dumfries, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Equal cards of the other colour fit too, and the stock comes one card at a time.",
        layout: "Eight columns start with one open card each. The next card lies open on the waste, and the other 43 are the stock.",
        tip: "Whole columns move in one step. Join short columns early to win empty ones.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["equal ranks", "whole columns", "alternating colours"],
    navigation: Navigation::Piles,
});
