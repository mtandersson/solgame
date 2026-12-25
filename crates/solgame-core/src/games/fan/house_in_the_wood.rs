use crate::games::freecell::table::{Table, SAME_SUIT};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};
use ZoneRole::{Foundation, Tableau};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("house-in-the-wood", "House in the Wood", None);

pub fn house_in_the_wood() -> Arc<GameSpec> {
    let either = Link {
        rank: RankStep::Adjacent,
        ..SAME_SUIT
    };
    let mut spec = Table {
        build: either,
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        ..Table::new(2, 35, 0)
    }
    .spec(IDENTITY);
    let rows = (0..3_u8).flat_map(|line| row(12, (0., 1.25 + 1.75 * f32::from(line))));
    lay_out(&mut spec, Tableau, rows);
    lay_out(&mut spec, Foundation, row(8, (2., 0.)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, house_in_the_wood, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Thirty-five little fans, up or down in suit, and nowhere to put a card aside.",
        layout: "The whole deck lies in 35 open fans: three cards in each, and two in the last one.",
        tip: "An empty fan stays empty, so every fan you clear is one place less. Clear those that hold the lowest cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "fans", "up or down", "same suit"],
    navigation: Navigation::Piles,
});
