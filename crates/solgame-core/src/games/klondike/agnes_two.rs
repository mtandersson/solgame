use crate::games::klondike::table::{dealt_base, open_staircase, Feed, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("agnes-two", "Agnes Two", None);

pub fn agnes_two() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..ALTERNATING
    };
    let mut spec = Table {
        opening: open_staircase(),
        onto: down,
        run: down,
        empty: EmptyAccepts::BelowFoundationBase,
        ..Table::new(
            2,
            10,
            Feed::Reserves {
                count: 10,
                cards: 1,
            },
        )
    }
    .spec(IDENTITY);
    dealt_base(&mut spec);
    let mut counts = [0; 3];
    for zone in &mut spec.zones {
        // Halves of a card across and quarters of a card down.
        let (kind, first, down) = match zone.role {
            ZoneRole::Foundation => (0, 4, 0),
            ZoneRole::Reserve => (1, 0, 4),
            ZoneRole::Tableau => (2, 0, 10),
            _ => continue,
        };
        zone.grid = (first + 2 * counts[kind], down);
        counts[kind] += 1;
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, agnes_two, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Agnes Bernauer with two decks, ten columns and ten reserves.",
        layout: "One card starts its foundation and sets the starting rank for all eight. Ten columns hold one to ten open cards, ten reserves hold one open card each, and the other 38 cards are the stock.",
        stock: "Deal one open card onto every reserve: three full rows and a last row of eight. No redeal.",
        tip: "Four rows from the stock cover the reserves. Look under them before you deal, and play what lies there first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "dealt base rank", "open", "reserves", "stock rows"],
    navigation: Navigation::Piles,
});
