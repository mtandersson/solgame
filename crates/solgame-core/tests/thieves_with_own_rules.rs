//! Relatives of Forty Thieves that deal, turn or hide their cards in a way of their
//! own, against those rules written again.

mod shared;

use shared::table::{count, legal, piles, single_moves, stock, walk, Face};
use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use ZoneRole::{Foundation, Stock, Tableau, Waste};

fn goes_home(pile: &[Face], card: Face, size: usize) -> bool {
    pile.len() < size
        && card.0 == pile.len() as u8 + 1
        && pile.last().is_none_or(|top| top.1 == card.1)
}

/// Down in alternating colours. Clubs are 0, diamonds 1, hearts 2 and spades 3.
fn alternates(top: Face, card: Face) -> bool {
    let red = |card: Face| card.1 == 1 || card.1 == 2;
    card.0 + 1 == top.0 && red(card) != red(top)
}

fn open_ends(game: &RuleGame) -> Vec<bool> {
    let columns = game.spec().zones_of(Tableau).into_iter();
    let is_open = |column| game.zone(column).last().is_none_or(|card| card.face_up);
    columns.map(is_open).collect()
}

const PLAYS: [(&str, ZoneRole); 2] = [("column", Tableau), ("waste", Waste)];
const TAKES: [(&str, ZoneRole); 2] = [("column", Tableau), ("home", Foundation)];

#[test]
fn every_move_follows_the_rules() {
    for id in ["carre-napoleon", "blind-patience", "octave"] {
        for seed in 1..=12 {
            walk(id, seed, 300, |before, _, _| {
                let open = open_ends(before);
                let size = if id == "octave" { 10 } else { 13 };
                let expected = single_moves(before, &PLAYS, &TAKES, |from, card, to, pile| {
                    if from.0 == "column" && !open[from.1] {
                        return false;
                    }
                    let Some(&top) = pile.last() else {
                        return match to.0 {
                            "home" => card.0 == 1,
                            _ => id != "carre-napoleon" || card.0 == 13,
                        };
                    };
                    match (to.0, id) {
                        ("home", _) => goes_home(pile, card, size),
                        (_, "carre-napoleon") => (card.0 + 1, card.1) == top,
                        _ => !open[to.1] || alternates(top, card),
                    }
                });
                assert_eq!(legal(before), expected, "{id} {seed}");
            });
        }
    }
}

#[test]
fn carre_napoleon_sends_cards_home_after_each_row() {
    let mut sent = 0;
    for seed in 1..=20 {
        let game = start("carre-napoleon", seed);
        let homes = piles(&game, Foundation);
        let columns = piles(&game, Tableau);
        assert_eq!(count(&game, Stock), 48);
        assert!(homes.iter().all(|home| !home.is_empty()));
        sent += homes.concat().len() - 8;
        for card in columns.iter().filter_map(|column| column.last()) {
            let fits = homes.iter().any(|home| goes_home(home, *card, 13));
            assert!(!fits, "{seed} {card:?}");
        }
    }
    assert!(sent > 20, "{sent}");
}

#[test]
fn blind_patience_turns_only_the_cards_that_the_player_picks() {
    let id = "blind-patience";
    let (mut turned, mut covered) = (0, 0);
    let opening = start(id, 1);
    assert!(open_ends(&opening).iter().all(|open| !open));
    for seed in 1..=12 {
        walk(id, seed, 300, |before, action, after| {
            let columns = before.spec().zones_of(Tableau);
            for (&column, open) in columns.iter().zip(open_ends(before)) {
                assert_eq!(before.can_apply(Action::TurnLastReserve(column)), !open);
            }
            let hidden = |game: &RuleGame| {
                let cards = columns.iter().flat_map(|&column| game.zone(column));
                cards.filter(|card| !card.face_up).count()
            };
            let picked = matches!(action, Action::TurnLastReserve(_));
            assert_eq!(hidden(before) - hidden(after), usize::from(picked));
            turned += usize::from(picked);
            if let Action::Move { to, .. } = action {
                covered += usize::from(before.zone(to).last().is_some_and(|card| !card.face_up));
            }
        });
    }
    assert!(turned > 20 && covered > 20, "{turned} {covered}");
}

/// With the house rule that moves runs over empty columns.
#[test]
fn a_run_leaves_a_hidden_card_as_it_is() {
    let mut moved = 0;
    for seed in 1..=40 {
        walk("blind-patience--ms", seed, 400, |before, _, _| {
            let columns = before.spec().zones_of(Tableau);
            for (&from, &to) in columns
                .iter()
                .flat_map(|a| columns.iter().map(move |b| (a, b)))
            {
                let pile = before.zone(from);
                let open = pile.iter().rev().take_while(|card| card.face_up).count();
                let count = open as u8;
                let action = Action::CompoundMove { from, count, to };
                if open == pile.len() || !before.can_apply(action) {
                    continue;
                }
                let mut after = before.clone();
                after.apply(action).unwrap();
                assert!(!after.zone(from).last().unwrap().face_up, "{seed}");
                moved += 1;
            }
        });
    }
    assert!(moved > 0);
}

#[test]
fn octave_opens_eight_wastes_in_the_last_round() {
    let mut last_rounds = 0;
    for seed in 1..=12 {
        walk("octave", seed, 500, |before, action, after| {
            let mut wastes = piles(before, Waste);
            let mut left = stock(before);
            let last = before.redeals_used() == 1;
            let drawable = !last && !(left.is_empty() && wastes[0].is_empty());
            assert_eq!(before.can_apply(Action::Draw), drawable, "{seed}");
            match action {
                Action::Draw if left.is_empty() => {
                    left = std::mem::take(&mut wastes[0]);
                    last_rounds += 1;
                }
                Action::Draw => wastes[0].push(left.remove(0)),
                Action::Move { from, .. } => {
                    let zones = before.spec().zones_of(Waste);
                    if let Some(at) = zones.iter().position(|&waste| waste == from) {
                        wastes[at].pop();
                    }
                }
                _ => unreachable!(),
            }
            if after.redeals_used() == 1 {
                for waste in wastes.iter_mut().filter(|waste| waste.is_empty()) {
                    if !left.is_empty() {
                        waste.push(left.remove(0));
                    }
                }
            }
            assert_eq!(piles(after, Waste), wastes, "{seed}");
            assert_eq!(stock(after), left, "{seed}");
        });
    }
    assert!(last_rounds > 5, "{last_rounds}");
}

#[test]
fn octave_is_won_by_a_search() {
    let worth = |game: &RuleGame| {
        let columns = piles(game, Tableau);
        let linked = |two: &&[Face]| alternates(two[0], two[1]);
        let runs = columns
            .iter()
            .map(|pile| pile.windows(2).filter(linked).count());
        let gaps = columns.iter().filter(|pile| pile.is_empty()).count();
        let good = 20 * count(game, Foundation) + 6 * runs.sum::<usize>() + 10 * gaps;
        good as i64 - 3 * count(game, Waste) as i64
    };
    assert!(first_win(start("octave", 7), 700, 60, worth).is_some());
}
