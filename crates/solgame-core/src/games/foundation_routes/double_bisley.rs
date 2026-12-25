use super::builders::link;
use super::two_way::{columns, finished, kind, onto_columns, table, Supply};
use crate::games::prelude::*;
use crate::games::shapes::builders::{column, lay_out, row};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-bisley", "Double Bisley", None);

pub fn double_bisley() -> Arc<GameSpec> {
    let homes = [
        kind(2, Rank::Ace, RankStep::Ascending, 13),
        kind(2, Rank::King, RankStep::Descending, 13).empty(),
    ];
    let mut spec = table(IDENTITY, 2, Supply::None, homes);
    columns(&mut spec, 24, 8, 4, 4);
    spec.rules.push(onto_columns(
        ZoneRole::Tableau,
        link(RankStep::Adjacent, SuitRule::Same),
        EmptyAccepts::None,
    ));
    let rows = (0..3_u8).flat_map(|i| row(8, (0., 1.75 * f32::from(i))));
    lay_out(&mut spec, ZoneRole::Tableau, rows);
    let homes = (0..4_u8).flat_map(|i| column(4, (8.5 + f32::from(i), 0.5)));
    lay_out(&mut spec, ZoneRole::Foundation, homes);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_bisley, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Bisley with two decks: sixteen foundations close in on every suit from both ends.",
        layout: "The eight Aces start foundations. The other 96 cards form 24 open columns of four, in three rows. Eight more foundations wait for the Kings.",
        objective: "Build every suit up from its Aces and down from its Kings until all 104 cards are on the foundations.",
        tip: "Each suit has four foundations. Once the Kings are out, almost any middle card has two ways to go.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "two way homes", "same suit", "24 columns"],
    navigation: Navigation::Piles,
});
