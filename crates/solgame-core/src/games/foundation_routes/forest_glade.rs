use super::two_way::{columns, finished, kind, onto_columns, table, Supply, BY_TWO};
use crate::games::klondike::table::{KINGS_ONLY, SAME_SUIT};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};
use ZoneRole::{Foundation, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("forest-glade", "Forest Glade", None);

pub fn forest_glade() -> Arc<GameSpec> {
    let odd = kind(2, Rank::Ace, BY_TWO, 7).empty();
    let even = kind(2, Rank::Two, BY_TWO, 6).empty();
    let mut spec = table(IDENTITY, 2, Supply::Rows, [odd, even]);
    columns(&mut spec, 16, 8, 3, 3);
    let places = (0..4_u8).flat_map(|line| row(4, (9., f32::from(line))));
    lay_out(&mut spec, Foundation, places);
    let places = row(8, (0.5, 1.25)).chain(row(8, (0.5, 3.)));
    lay_out(&mut spec, Tableau, places);
    spec.rules
        .push(onto_columns(Tableau, SAME_SUIT, KINGS_ONLY));
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::GapsThenRow(16),
        per_pile: 3,
        redeals: 0,
    });
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![3; 16],
        order: GatherOrder::Columns,
        cells: false,
        shuffled: true,
        with_stock: true,
        faces: GatherFaces::Open,
        first: None,
    });
    spec.deal.push(DealStep::REST);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, forest_glade, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Foundations that take every other rank, and gaps that you can fill with three new cards.",
        layout: "Sixteen fans have three open cards each. The other 56 cards are the stock.",
        stock: "Deal three open cards to every empty column. When no column is empty nothing can be dealt. Twice you may redeal (D), at any time: the cards in the columns and the stock are shuffled together, sixteen columns get three cards each, and the rest is the new stock.",
        tip: "Decide for each gap whether a King or three new cards help most. A redeal shuffles the stock in too.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "fans", "every second rank", "two redeals"],
    navigation: Navigation::Piles,
});
