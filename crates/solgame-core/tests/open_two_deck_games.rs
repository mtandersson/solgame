//! Games with two decks or more that lie open: what sets them apart, as it is played.

mod shared;

use shared::table::{count, legal, piles, place, walk, Face};
use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use std::cell::Cell;
use ZoneRole::{Foundation, Tableau, Waste};

#[test]
fn every_king_begins_a_column() {
    for (id, aces_home, king_first) in [
        ("cats-tail", false, false),
        ("snake", true, false),
        ("retinue", true, true),
    ] {
        for seed in 1..=50 {
            let game = start(id, seed);
            for (at, column) in piles(&game, Tableau).iter().enumerate() {
                let kings = column.iter().filter(|card| card.0 == 13).count();
                let leads = column.first().is_some_and(|card| card.0 == 13);
                assert_eq!(kings, usize::from(leads), "{id} {seed}");
                assert!(leads || at == 0 || column.is_empty(), "{id} {seed}");
                assert!(leads || !king_first, "{id} {seed}");
            }
            let homes = piles(&game, Foundation);
            assert_eq!(homes.concat().len(), if aces_home { 8 } else { 0 });
            assert!(homes.concat().iter().all(|card| card.0 == 1));
        }
    }
}

#[test]
fn aces_dealt_home_are_built_on_in_their_suit() {
    let mut twos = 0;
    for seed in 1..=40 {
        let mut game = start("snake", seed);
        while let Some(action) = home_move(&game) {
            game.apply(action).unwrap();
            twos += 1;
        }
        for home in piles(&game, Foundation) {
            assert!(home.iter().all(|card| card.1 == home[0].1));
        }
        for column in piles(&game, Tableau) {
            // Both Aces of each suit are home, so a loose Two would have followed.
            assert!(column.last().is_none_or(|card| card.0 != 2));
        }
    }
    assert!(twos > 10, "{twos}");
}

fn home_move(game: &RuleGame) -> Option<Action> {
    let home = |to| place(game, to).0 == "home";
    let mut actions = game.legal_actions().into_iter();
    actions.find(|action| matches!(action, Action::Move { to, .. } if home(*to)))
}

#[test]
fn a_cell_of_busy_cards_opens_when_both_columns_below_are_empty() {
    let (kept, freed) = (Cell::new(0), Cell::new(0));
    let look = |game: &RuleGame| {
        let columns = piles(game, Tableau);
        let moves = legal(game);
        for (at, cell) in piles(game, ZoneRole::Cell).iter().enumerate() {
            let leaves = moves.iter().any(|(from, ..)| *from == ("cell", at));
            let open = columns[2 * at].is_empty() && columns[2 * at + 1].is_empty();
            // Any card can go to one of the two empty columns.
            assert_eq!(leaves, open && !cell.is_empty());
            kept.set(kept.get() + usize::from(!cell.is_empty() && !open));
            freed.set(freed.get() + usize::from(leaves));
        }
        worth(game)
    };
    assert!(first_win(start("busy-cards", 98), 400, 5, look).is_some());
    assert!(kept.get() > 100 && freed.get() > 0, "{kept:?} {freed:?}");
}

#[test]
fn side_stacks_give_back_their_top_card_only() {
    for (id, size) in [("limpopo", 4), ("zerline", 4), ("zerline-three-decks", 6)] {
        let (mut full, mut left) = (0, 0);
        for seed in 1..=20 {
            walk(id, seed, 300, |before, action, after| {
                let Action::Move { from, count, to } = action else {
                    return;
                };
                let (from, to) = (place(before, from), place(before, to));
                let (old, new) = (piles(before, ZoneRole::Cell), piles(after, ZoneRole::Cell));
                full += usize::from(new.iter().any(|stack| stack.len() == size));
                assert!(new.iter().all(|stack| stack.len() <= size), "{id}");
                if from.0 == "cell" {
                    left += 1;
                    assert_eq!(count, 1);
                    assert_eq!(new[from.1], old[from.1][..old[from.1].len() - 1]);
                }
                assert!(to.0 != "cell" || from.0 == "column", "{id}");
            });
        }
        assert!(full > 0 && left > 0, "{id}: {full} {left}");
    }
}

#[test]
fn eight_of_each_rank_go_home_in_double_footling() {
    let mut most = 0;
    for seed in 1..=60 {
        walk("double-footling", seed, 400, |_, _, after| {
            let home = &piles(after, Foundation)[0];
            let ranks = home.iter().enumerate();
            assert!({ ranks }.all(|(at, card)| usize::from(card.0) == at / 8 + 1));
            most = most.max(home.len());
        });
    }
    assert!(most > 0);
}

#[test]
fn piles_that_run_out_are_filled_only_while_there_is_a_stock() {
    for (id, supply) in [("chequers", 4), ("caprice", 84)] {
        let (mut filled, mut empty) = (0, 0);
        for seed in 1..=20 {
            walk(id, seed, 500, |before, _, after| {
                let left = count(after, ZoneRole::Stock);
                let gaps = piles(after, Tableau).iter().any(Vec::is_empty);
                assert!(!gaps || left == 0, "{id}");
                assert!(left <= supply);
                filled += usize::from(left < count(before, ZoneRole::Stock));
                empty += usize::from(gaps);
            });
        }
        assert!(filled > 0 && empty > 0, "{id}: {filled} {empty}");
    }
}

/// Cards at home, cards that lie as they will leave, and low cards that nothing covers.
fn worth(game: &RuleGame) -> i64 {
    let order = |two: &[Face]| two[0].0.abs_diff(two[1].0) == 1;
    let pairs = |column: &Vec<Face>| column.windows(2).filter(|two| order(two)).count();
    let covers = |column: &Vec<Face>| {
        let mut low = 14;
        let over = column.iter().filter(|card| {
            let covers = card.0 > low;
            low = low.min(card.0);
            covers
        });
        over.count()
    };
    let columns = piles(game, Tableau);
    let gaps = columns.iter().filter(|column| column.is_empty()).count();
    let loose = count(game, ZoneRole::Cell) + count(game, Waste);
    let sum = |of: &dyn Fn(&Vec<Face>) -> usize| columns.iter().map(of).sum::<usize>() as i64;
    20 * count(game, Foundation) as i64 + 10 * gaps as i64 + 4 * sum(&pairs)
        - 10 * sum(&covers)
        - 8 * loose as i64
}

#[test]
fn games_are_won_by_a_search() {
    for (id, seed) in [
        ("capricieuse", 103),
        ("caprice", 3),
        ("chequers", 2),
        ("zerline", 4),
    ] {
        let won = first_win(start(id, seed), 900, 5, worth);
        assert!(won.is_some(), "{id}");
    }
}
