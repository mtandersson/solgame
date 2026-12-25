use crate::games::freecell::table::{Table, SAME_SUIT};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};
use ZoneRole::{Foundation, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cromwell", "Cromwell", None);

pub fn cromwell() -> Arc<GameSpec> {
    let mut spec = Table {
        build: SAME_SUIT,
        max_run: MaxRun::Unlimited,
        empty: EmptyAccepts::None,
        ..Table::new(2, 26, 0)
    }
    .spec(IDENTITY);
    let rows = row(13, (0., 1.25)).chain(row(13, (0., 3.5)));
    lay_out(&mut spec, Tableau, rows);
    lay_out(&mut spec, Foundation, row(8, (2.5, 0.)));
    spec.raise_buried = true;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cromwell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Twenty-six fans in suit where runs move, and one covered card may come to the top.",
        layout: "The whole deck lies in 26 open fans of four.",
        tip: "Look for the deepest Aces and Twos first. The one raise should go to a card that no move can free.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "fans", "same suit", "one raise"],
    navigation: Navigation::Piles,
});
