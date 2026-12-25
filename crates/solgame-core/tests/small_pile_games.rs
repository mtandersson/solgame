//! Two-deck games with many small columns: which moves they allow while they are played.

mod shared;

use shared::table::{count, legal, piles, place, single_moves, walk, Face, Place};
use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

const COLUMN: (&str, ZoneRole) = ("column", Tableau);
const WASTE: (&str, ZoneRole) = ("waste", Waste);
const HOME: (&str, ZoneRole) = ("home", Foundation);
const RESERVE: (&str, ZoneRole) = ("reserve", Reserve);

fn next_to(card: Face, under: Face) -> bool {
    card.1 == under.1 && card.0.abs_diff(under.0) == 1
}

/// Up or down in suit, and always the way the column already goes.
fn keeps_on(card: Face, column: &[Face]) -> bool {
    match column {
        [] => true,
        [one] => next_to(card, *one),
        [.., under, top] => next_to(card, *top) && card.0 != under.0,
    }
}

/// Whether the card is the next of its home: up from `first` to King and down again.
fn goes_home(card: Face, home: usize, pile: &[Face], first: u8) -> bool {
    let up = first..=13;
    let ranks: Vec<u8> = if first == 1 {
        up.clone().chain(up.rev()).collect()
    } else {
        up.clone().chain([1]).chain(up.rev()).chain([1]).collect()
    };
    card.1 == home && ranks.get(pile.len()) == Some(&card.0)
}

#[test]
fn columns_go_one_way_and_foundations_both() {
    for (id, first) in [("union-square", 1), ("boomerang", 7), ("solid-square", 1)] {
        let (mut turned, mut built) = (0, 0);
        for seed in 1..=15 {
            walk(id, seed, 400, |_, _, after| {
                let fits = |_: Place, card: Face, to: Place, pile: &[Face]| {
                    if to.0 == "home" {
                        return goes_home(card, to.1, pile, first);
                    }
                    let round = |top: Face| card.1 == top.1 && card.0.abs_diff(top.0) == 12;
                    match (id, pile.last()) {
                        ("union-square", None) => true,
                        (_, None) => false,
                        ("solid-square", Some(&top)) => next_to(card, top) || round(top),
                        _ => keeps_on(card, pile),
                    }
                };
                let ours = single_moves(after, &[COLUMN, WASTE], &[COLUMN, HOME], fits);
                assert_eq!(legal(after), ours, "{id} {seed}");
                let columns = piles(after, Tableau);
                built += columns.iter().filter(|column| column.len() > 2).count();
                let turns = |three: &[Face]| three[0].0 == three[2].0;
                turned += columns
                    .iter()
                    .filter(|column| column.windows(3).any(turns))
                    .count();
            });
        }
        assert!(built > 0, "{id}");
        assert_eq!(turned > 0, id == "solid-square", "{id}");
    }
}

#[test]
fn runs_do_not_turn_a_column_round_either() {
    let mut runs = 0;
    for seed in 1..=30 {
        walk("union-square--mr", seed, 400, |_, action, after| {
            runs += usize::from(matches!(action, Action::Move { count: 2.., .. }));
            for column in piles(after, Tableau) {
                let turns = |three: &[Face]| three[0].0 == three[2].0;
                assert!(!column.windows(3).any(turns), "{column:?}");
            }
        });
    }
    assert!(runs > 0);
}

#[test]
fn a_picture_plays_only_to_the_frame_in_its_own_line() {
    let mut played = 0;
    for seed in 1..=20 {
        walk("frames", seed, 300, |before, action, after| {
            let fits = |from: Place, card: Face, to: Place, pile: &[Face]| {
                if to.0 == "home" {
                    return from.0 == "column" && goes_home(card, to.1, pile, 1);
                }
                let in_line = match to.1 {
                    0..8 => from.1 % 4 == to.1 % 4,
                    _ => from.1 / 4 == (to.1 - 8) % 3,
                };
                (from.0 == "column" || in_line) && keeps_on(card, pile)
            };
            let ours = single_moves(after, &[COLUMN, RESERVE], &[COLUMN, HOME], fits);
            assert_eq!(legal(after), ours, "{seed}");
            let Action::Move { from, .. } = action else {
                return;
            };
            if place(before, from).0 == "reserve" {
                played += 1;
                let whole = piles(after, Reserve).iter().all(|pile| pile.len() == 1);
                assert!(whole || count(after, Stock) + count(after, Waste) == 0);
            }
        });
    }
    assert!(played > 20, "{played}");
}

#[test]
fn side_piles_take_cards_from_the_waste_only() {
    for id in ["new-york", "interment", "gotham", "big-apple"] {
        let (mut parked, mut gaps) = (0, 0);
        for seed in 1..=15 {
            walk(id, seed, 400, |_, _, after| {
                assert!(count(after, Waste) <= 1, "{id}");
                let columns = piles(after, Tableau);
                let cells = piles(after, Cell);
                for (from, cards, to) in legal(after) {
                    if to.0 == "cell" {
                        assert_eq!(cards, 1);
                        let room = cells[to.1].is_empty();
                        assert!(from.0 == "waste" || id == "big-apple" && room, "{id}");
                        parked += 1;
                    }
                    if to.0 == "column" && columns[to.1].is_empty() {
                        assert!(from.0 != "column", "{id}");
                        gaps += 1;
                    }
                }
            });
        }
        assert!(parked > 0, "{id}");
        // The stock fills the gaps of Interment while it lasts.
        assert!(gaps > 0 || id == "interment", "{id}");
    }
}

#[test]
fn the_tomb_of_interment_fills_the_five_open_places() {
    let mut rose = 0;
    for seed in 1..=20 {
        walk("interment", seed, 400, |before, _, after| {
            let tomb = |game: &RuleGame| piles(game, Reserve)[0].len();
            rose += tomb(before) - tomb(after);
            let open = piles(after, Reserve)[1..]
                .iter()
                .all(|pile| pile.len() == 1);
            assert!(open || tomb(after) == 0);
            assert!(legal(after)
                .iter()
                .all(|(from, ..)| *from != ("reserve", 0)));
        });
    }
    assert!(rose > 10, "{rose}");
}

#[test]
fn a_queen_and_a_king_of_adela_wait_for_their_jack() {
    let (mut courts, mut waiting) = (0, 0);
    for seed in 1..=30 {
        walk("adela", seed, 400, |_, _, after| {
            let homes = piles(after, Foundation);
            for (at, home) in homes.iter().enumerate().skip(8) {
                assert!(home.is_empty() || !homes[at % 8].is_empty());
                courts += home.len();
            }
            let to_home = legal(after);
            for (at, column) in piles(after, Tableau).iter().enumerate() {
                let Some(&(rank @ 12.., suit)) = column.last() else {
                    continue;
                };
                let row = 8 * usize::from(rank - 11);
                let open = [suit, suit + 4]
                    .into_iter()
                    .any(|jack| !homes[jack].is_empty() && homes[row + jack].is_empty());
                let goes = to_home
                    .iter()
                    .any(|(from, _, to)| *from == ("column", at) && to.0 == "home");
                assert_eq!(goes, open);
                waiting += usize::from(!open);
            }
        });
    }
    assert!(courts > 0 && waiting > 0);
}

#[test]
fn forest_glade_deals_three_cards_to_each_gap_and_to_nothing_else() {
    let (mut dealt, mut again) = (0, 0);
    for seed in 1..=40 {
        walk("forest-glade", seed, 300, |before, action, after| {
            let (old, new) = (piles(before, Tableau), piles(after, Tableau));
            match action {
                Action::DealRow => {
                    dealt += 1;
                    let mut left = count(before, Stock);
                    for (old, new) in old.iter().zip(&new) {
                        let due = if old.is_empty() { left.min(3) } else { 0 };
                        left -= due;
                        assert_eq!(new.len(), old.len() + due);
                    }
                }
                Action::Redeal => again += 1,
                _ => {}
            }
            let gap = new.iter().any(Vec::is_empty);
            let can = after.legal_actions().contains(&Action::DealRow);
            assert_eq!(can, gap && count(after, Stock) > 0);
        });
    }
    assert!(dealt > 0 && again > 0, "{dealt} {again}");
}

#[test]
fn both_cards_of_glacier_are_played_before_the_next_two() {
    let mut pairs = 0;
    for seed in 1..=20 {
        walk("glacier", seed, 300, |before, action, after| {
            if action == Action::Draw {
                assert_eq!((count(before, Waste), count(after, Waste)), (0, 2));
                pairs += 1;
            }
        });
    }
    assert!(pairs > 20, "{pairs}");
}

/// Cards at home, cards in order, and cards that lie on lower ones.
fn worth(game: &RuleGame) -> i64 {
    let columns = piles(game, Tableau);
    let mut sum = 20 * count(game, Foundation) as i64;
    for pile in columns.iter().chain(&piles(game, Cell)) {
        let mut low = 14;
        for card in pile {
            sum -= 6 * i64::from(card.0 > low);
            low = low.min(card.0);
        }
        let pairs = pile.windows(2).filter(|two| next_to(two[0], two[1]));
        sum += 4 * pairs.count() as i64;
    }
    let gaps = columns.iter().filter(|column| column.is_empty()).count();
    // Every card dealt is a step on the way.
    let waits = 8 * count(game, Stock) + 4 * count(game, Waste) + 3 * count(game, Cell);
    sum + 6 * gaps as i64 - waits as i64
}

#[test]
fn games_are_won_by_a_search() {
    for (id, seed) in [
        ("new-york", 4),
        ("gotham", 1),
        ("big-apple", 3),
        ("skippy", 4),
        ("dover", 53),
        ("cromwell", 4),
        ("house-in-the-wood", 1),
        ("house-on-the-hill", 6),
        ("forest-glade", 22),
        ("voracious", 6),
        ("interment", 6),
    ] {
        let won = first_win(start(id, seed), 900, 5, worth);
        assert!(won.is_some(), "{id}");
    }
    // Here it pays to play what lies open before the next card comes.
    let slowly =
        |game: &RuleGame| worth(game) + (8 * count(game, Stock) + count(game, Waste)) as i64;
    for (id, seed) in [("boomerang", 120), ("adela", 166), ("marshal", 20)] {
        let won = first_win(start(id, seed), 900, 5, slowly);
        assert!(won.is_some(), "{id}");
    }
}
