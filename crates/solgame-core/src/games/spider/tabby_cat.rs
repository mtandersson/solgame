use super::table::{Finish, Table, ANY_SUIT, ROUND, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("tabby-cat", "Tabby Cat", None);

pub fn tabby_cat() -> Arc<GameSpec> {
    cat(IDENTITY, 1)
}

/// Four columns and a tail beside them that takes a whole run.
pub(super) fn cat(identity: BuiltinIdentity, decks: u8) -> Arc<GameSpec> {
    let mut spec = Table {
        onto: ROUND,
        run: ROUND,
        finish: Finish::Runs(ANY_SUIT),
        cells: 1,
        rows: Some(ROWS),
        ..Table::spider(decks, vec![(1, 1); 4])
    }
    .spec(identity);
    let cell = spec.first_of(Cell).expect("the cat has a tail");
    let zone = &mut spec.zones[cell.index()];
    zone.grid = (4, 1);
    zone.layout = Layout::FanDown;
    zone.capacity = None;
    for rule in &mut spec.rules {
        if rule.to == Cell {
            rule.onto.rank = RankStep::Never;
        }
        rule.max_run = MaxRun::Unlimited;
        rule.run = ROUND;
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tabby_cat, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 400 }),
    family: Family::Spider,
    rules: RuleText {
        summary: "Four columns, and a tail that holds a whole run.",
        layout: "Four columns of one open card. The cell beside them, the tail, starts empty, and the other 48 cards are the stock.",
        tip: "Suits never matter. Join runs into longer ones before each deal, and keep the tail free to turn them round.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["any suit", "king on ace", "cell for a run", "stock rows"],
});
