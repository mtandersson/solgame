//! Foundations that go up through a suit and then down again.

use super::builders::{one, stock_game};
use super::two_way::{columns, onto_columns, GAPS_ONLY};
use crate::games::prelude::*;
use crate::games::shapes::builders::{column, lay_out, row};
use Rank::*;
use ZoneRole::{Foundation, Stock, Tableau, Waste};

pub(super) static UP_AND_DOWN: [Rank; 26] = [
    Ace, Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Jack, Queen, King, King, Queen,
    Jack, Ten, Nine, Eight, Seven, Six, Five, Four, Three, Two, Ace,
];
pub(super) static SEVEN_TO_ACE: [Rank; 16] = [
    Seven, Eight, Nine, Ten, Jack, Queen, King, Ace, King, Queen, Jack, Ten, Nine, Eight, Seven,
    Ace,
];

/// Single cards in rows between the stock and four foundations with these ranks.
pub(super) fn square(
    identity: BuiltinIdentity,
    count: u8,
    wide: u8,
    onto: Link,
    empty: EmptyAccepts,
    ranks: &'static [Rank],
) -> GameSpec {
    let mut spec = stock_game(identity, 2, 0);
    spec.zones.extend(Suit::ALL.map(|suit| {
        let name = format!("foundation{}", suit as u8 + 1);
        ZoneSpec::new(name, Foundation, Layout::Pile, (0, 0))
            .fixed_suit(suit)
            .in_order(ranks)
    }));
    columns(&mut spec, count, wide, 1, 1);
    spec.deal.push(DealStep::REST);
    spec.rules
        .extend([Tableau, Waste].map(|from| onto_columns(from, onto, empty)));
    spec.rules
        .extend([Tableau, Waste].map(|from| one(from, Foundation, GAPS_ONLY)));
    lay_out(&mut spec, Stock, row(1, (0., 0.)));
    lay_out(&mut spec, Waste, row(1, (0., 1.25)));
    let homes = column(4, (2.5 + f32::from(wide), 0.));
    lay_out(&mut spec, Foundation, homes);
    let lines = (0..count / wide).flat_map(|line| row(wide, (1.75, 2.25 * f32::from(line))));
    lay_out(&mut spec, Tableau, lines);
    spec
}

/// Each column goes either up or down.
pub(super) fn one_way(spec: &mut GameSpec) {
    for zone in &mut spec.zones {
        zone.one_way = zone.role == Tableau;
    }
}
