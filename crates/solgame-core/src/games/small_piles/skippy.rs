use super::builders::in_rows;
use crate::games::klondike::table::{dealt_base, equal, with_cells, Feed, Table, ANY_SUIT};
use crate::games::prelude::*;
use crate::games::shapes::builders::{column, lay_out};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("skippy", "Skippy", None);

pub fn skippy() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..ANY_SUIT
    };
    let mut spec = Table {
        opening: equal(16, 4, 4),
        onto: down,
        run: down,
        max_run: MaxRun::One,
        empty: EmptyAccepts::BelowFoundationBase,
        ..Table::new(
            2,
            16,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    with_cells(&mut spec, 4, 1);
    dealt_base(&mut spec);
    in_rows(&mut spec, 8);
    lay_out(&mut spec, ZoneRole::Cell, column(4, (0., 1.25)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, skippy, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Sixteen open fans, four cells and one pass through the stock.",
        layout: "One card starts its foundation and sets the starting rank for all eight. Sixteen columns in two rows hold four open cards each. Four cells are empty. The other 39 cards are the stock.",
        tip: "Any suit fits, so most cards can be reached. Keep the cells for those one rank below a foundation's first card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "sixteen columns", "four cells", "dealt base rank"],
    navigation: Navigation::Piles,
});
