use super::builders::link;
use super::two_way::Kind;
use super::two_way::{columns, filled_from, finished, onto_columns, table, up_and_down, Supply};
use crate::games::prelude::*;
use crate::games::shapes::builders::{column, lay_out, row};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("chequers", "Chequers", None);

pub fn chequers() -> Arc<GameSpec> {
    let homes = up_and_down().map(Kind::empty);
    let mut spec = table(IDENTITY, 2, Supply::Rows, homes);
    spec.deal_row = None;
    columns(&mut spec, 25, 9, 4, 4);
    spec.refill = filled_from(ZoneRole::Stock, None);
    spec.rules.push(onto_columns(
        ZoneRole::Tableau,
        link(RankStep::Adjacent, SuitRule::Same),
        EmptyAccepts::Any,
    ));
    let rows = [(9, 0.), (8, 1.75), (8, 3.5)];
    let places = rows.into_iter().flat_map(|(count, y)| row(count, (0., y)));
    lay_out(&mut spec, ZoneRole::Tableau, places);
    let homes = column(4, (9.5, 1.)).chain(column(4, (10.5, 1.)));
    lay_out(&mut spec, ZoneRole::Foundation, homes);
    lay_out(&mut spec, ZoneRole::Stock, row(1, (10., 0.)));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chequers, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Twenty-five small piles that build both ways, and eight foundations that wait for Aces and Kings.",
        layout: "Twenty-five piles hold four open cards each. The last four cards are the stock.",
        stock: "The first four empty piles are filled from the stock at once, one card each. You never deal yourself, and there is no redeal.",
        tip: "Four piles are filled again from the stock. Empty the first ones early, so that the gaps after them are yours to use.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "up or down", "same suit", "25 piles"],
    navigation: Navigation::Piles,
});
