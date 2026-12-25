use crate::games::prelude::*;
use crate::games::shapes::builders::{in_suit, row, Shape, NEVER};

use ZoneRole::{Reserve, Stock, Tableau, Waste};

/// The suits of the foundations that go up and of those that go down.
pub(super) type Suits<'a> = (&'a [Suit], &'a [Suit]);

pub(super) const ONE_OF_EACH: Suits = (&Suit::ALL, &Suit::ALL);

/// Foundations side by side, up from Aces and then down from Kings, that all hold
/// their first card.
fn started_homes(shape: &mut Shape, (up, down): Suits) {
    let ways = [
        (Rank::Ace, RankStep::Ascending, up, 0),
        (Rank::King, RankStep::Descending, down, up.len()),
    ];
    for (rank, step, suits, left) in ways {
        let places = row(suits.len() as u8, (left as f32, 0.));
        let homes = shape.homes(rank, step, 13, places);
        for (home, &suit) in homes.iter().zip(suits) {
            shape.0.zones[home.index()].fixed_suit = Some(suit);
        }
        shape.start_homes(&homes, rank);
    }
}

/// Open reserves, and wastes that are built up or down in suit with their cards. The
/// wastes can be turned over twice.
pub(super) fn built_wastes(
    mut shape: Shape,
    homes: Suits,
    reserves: (u8, u8),
    wastes: u8,
    empty: EmptyAccepts,
) -> Shape {
    started_homes(&mut shape, homes);
    let across = f32::from((homes.0.len() + homes.1.len()) as u8);
    let (count, height) = reserves;
    let left = (across - f32::from(count)) / 2.;
    shape.piles("reserve", Reserve, Layout::FanDown, row(count, (left, 1.)));
    shape.deal(Reserve, vec![height; count.into()], height);

    let left = (across - 1. - f32::from(wastes)) / 2.;
    // Long reserves need all the height.
    let (left, y) = if height > 4 { (0., 1.25) } else { (left, 3.25) };
    let (stock, first) = ((left, y), (left + 1., y));
    if wastes == 1 {
        shape.waste(2, stock, first);
    } else {
        shape.piles("stock", Stock, Layout::Pile, [stock]);
        shape.piles("waste", Waste, Layout::Pile, row(wastes, first));
        shape.0.deal_row = Some(DealRowRule {
            to: Waste,
            require_no_empty: false,
            width: DealRowWidth::AllowFinalPartial,
            per_pile: 1,
            redeals: 2,
        });
    }
    let beside = in_suit(RankStep::AdjacentWrap);
    let builders: &[_] = if wastes == 1 {
        &[Reserve]
    } else {
        &[Reserve, Waste]
    };
    shape.singles(builders, Waste, beside, empty);
    shape.play_home(&[Reserve, Waste]);
    shape
}

/// Columns of one card, and reserves of six that the stock deals to two by two. An
/// empty reserve holds any one card.
pub(super) fn dealt_reserves(
    mut shape: Shape,
    columns: u8,
    reserves: u8,
    step: RankStep,
) -> std::sync::Arc<GameSpec> {
    let across = shape.0.zones_of(ZoneRole::Foundation).len() as u8;
    // With many foundations there is no room for the reserves beside the columns.
    let (stock, first_reserve) = if across > 8 {
        let left = f32::from(across - reserves) / 2.;
        ((f32::from(across) + 0.25, 0.), (left, 3.))
    } else {
        let left = f32::from(across) + 0.5;
        ((left, 0.), (left, 1.))
    };
    let left = f32::from(across - columns) / 2.;
    shape.piles("stock", Stock, Layout::Pile, [stock]);
    shape.piles("column", Tableau, Layout::FanDown, row(columns, (left, 1.)));
    let places = row(reserves, first_reserve);
    shape.piles("reserve", Reserve, Layout::FanDown, places);
    shape.deal(Tableau, vec![1; columns.into()], 1);
    shape.deal(Reserve, vec![6; reserves.into()], 6);
    let both = [Tableau, Reserve];
    shape.singles(&both, Tableau, in_suit(step), EmptyAccepts::Any);
    shape.singles(&both, Reserve, NEVER, EmptyAccepts::Any);
    shape.play_home(&both);
    shape.0.deal_row = Some(DealRowRule {
        to: Reserve,
        require_no_empty: false,
        width: DealRowWidth::LastRowTo(Tableau),
        per_pile: 2,
        redeals: 0,
    });
    shape.finish()
}
