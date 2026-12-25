use super::table::Table;
use crate::games::prelude::*;
use crate::games::shapes::builders::{column, lay_out, row};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cats-tail", "Cat's Tail", None);

/// The cells above the columns and the foundations beside them, which leaves the most
/// room for columns of any length.
pub(super) fn homes_beside(mut spec: GameSpec) -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let homes = column(4, (9.5, 0.)).chain(column(4, (10.5, 0.)));
    lay_out(&mut spec, Foundation, homes);
    lay_out(&mut spec, Cell, row(9, (0., 0.)));
    lay_out(&mut spec, Tableau, row(9, (0., 1.)));
    spec.finish()
}

pub fn cats_tail() -> Arc<GameSpec> {
    let spec = Table {
        deal: vec![DealStep::PilesFromRank {
            role: ZoneRole::Tableau,
            rank: Rank::King,
            home: None,
            first: false,
        }],
        max_run: MaxRun::Unlimited,
        empty: EmptyAccepts::None,
        ..Table::new(2, 9, 8)
    }
    .spec(IDENTITY);
    homes_beside(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cats_tail, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "All cards are dealt in one go, and every King starts a new column.",
        layout: "The whole deck lies open. The deal fills one column after another, and each King that turns up starts the next one, so the columns differ a lot in length. At most nine are used. Eight cells are empty.",
        tip: "An empty column stays empty, so there is no hurry to clear one. The long columns are the ones to dig in.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "uneven columns", "eight cells", "all cards open"],
    navigation: Navigation::Piles,
});
