//! Two-deck games that clear the table or sort its rows: what they allow while they are
//! played.

mod shared;

use shared::table::{count, legal, piles, single_moves, stock, walk, Face, Place};
use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use ZoneRole::{Cell, Discard, Foundation, Reserve, Stock, Tableau, Waste};

const COLUMN: (&str, ZoneRole) = ("column", Tableau);
const WASTE: (&str, ZoneRole) = ("waste", Waste);
const HOME: (&str, ZoneRole) = ("home", Foundation);
const RESERVE: (&str, ZoneRole) = ("reserve", Reserve);

fn beside(card: Face, top: Face) -> bool {
    card.0.abs_diff(top.0) == 1
}

fn beside_or_round(card: Face, top: Face) -> bool {
    matches!(card.0.abs_diff(top.0), 1 | 12)
}

fn is_red(card: Face) -> bool {
    matches!(card.1, 1 | 2)
}

#[test]
fn a_card_of_a_fir_tree_is_free_once_nothing_lies_on_it() {
    let mut played = 0;
    for seed in 1..=20 {
        walk("three-fir-trees", seed, 200, |_, _, after| {
            let cards = piles(after, Tableau);
            let free = |at: usize| {
                let (tree, card) = (at / 16 * 16, at % 16);
                let row = card / 3 * 3;
                let above = match card - row {
                    0 => vec![row + 1, row + 2],
                    _ => vec![row + 3],
                };
                let gone = |card: usize| card > 15 || cards[tree + card].is_empty();
                above.into_iter().all(gone)
            };
            let fits = |from: Place, card: Face, _: Place, pile: &[Face]| {
                free(from.1) && beside(card, pile[pile.len() - 1])
            };
            assert_eq!(legal(after), single_moves(after, &[COLUMN], &[WASTE], fits));
            played = played.max(48 - count(after, Tableau));
        });
    }
    assert!(played > 20, "{played}");
}

#[test]
fn aces_on_the_reserve_buy_back_the_first_cards_of_the_waste() {
    let (mut bought, mut saved) = (0, 0);
    for seed in 1..=60 {
        walk("kings-way", seed, 200, |before, action, after| {
            let fits = |from: Place, card: Face, to: Place, pile: &[Face]| match to.0 {
                "waste" => {
                    let top = pile[pile.len() - 1];
                    from.0 == "column" && beside(card, top) && is_red(card) != is_red(top)
                }
                _ => from.0 == "waste" && card.0 == 1,
            };
            let mut ours = single_moves(after, &[COLUMN, WASTE], &[WASTE, RESERVE], fits);
            // The Kings stay.
            let columns = piles(after, Tableau);
            ours.retain(|(from, ..)| from.0 != "column" || columns[from.1].len() > 1);
            assert_eq!(legal(after), ours, "{seed}");
            saved = saved.max(count(after, Reserve));
            if action == Action::Draw && count(before, Stock) == 0 {
                let aces = count(before, Reserve);
                let waste = piles(before, Waste).concat();
                assert_eq!(stock(after), waste[..aces]);
                assert_eq!(piles(after, Waste).concat(), waste[aces..]);
                bought += aces;
            }
        });
    }
    assert!(bought > 20 && saved > 2, "{bought} {saved}");
}

#[test]
fn both_foundations_of_a_suit_colour_take_cards_up_and_down() {
    let mut home = 0;
    for seed in 1..=5 {
        walk("double-uintah", seed, 200, |_, _, after| {
            let fits = |_: Place, card: Face, _: Place, pile: &[Face]| {
                let top = pile[pile.len() - 1];
                beside_or_round(card, top) && is_red(card) == is_red(top)
            };
            assert_eq!(legal(after), single_moves(after, &[WASTE], &[HOME], fits));
            home = home.max(count(after, Foundation));
        });
    }
    assert!(home > 50, "{home}");
}

#[test]
fn no_column_of_double_nestor_repeats_a_rank() {
    for seed in 1..=2_000 {
        for column in piles(&start("double-nestor", seed), Tableau) {
            let ranks: std::collections::HashSet<_> = column.iter().map(|card| card.0).collect();
            assert_eq!(ranks.len(), 10, "{seed}");
        }
    }
}

#[test]
fn the_lucky_number_waits_until_a_set_is_complete() {
    let (mut sets, mut waited) = (0, 0);
    for seed in 1..=40 {
        walk("the-lucky-number", seed, 200, |before, _, after| {
            let actions = after.legal_actions();
            let gaps = piles(after, Tableau).iter().any(Vec::is_empty);
            let supply = count(after, Stock) + count(after, Waste);
            match count(after, Cell) {
                0 => {
                    assert!(!gaps || supply == 0);
                    assert_eq!(actions.contains(&Action::Draw), count(after, Stock) > 0);
                    sets += usize::from(count(before, Cell) == 2);
                }
                held => {
                    assert!(held < 3 && !actions.contains(&Action::Draw));
                    waited += usize::from(gaps && supply > 0);
                }
            }
            for (from, _, to) in legal(after) {
                let source = if from.0 == "waste" { Waste } else { Tableau };
                let card = *piles(after, source)[from.1].last().unwrap();
                assert_eq!((to.0, usize::from(card.0)), ("cell", 11 + to.1));
            }
        });
    }
    assert!(sets > 10 && waited > 10, "{sets} {waited}");
}

#[test]
fn cards_on_the_eiffel_tower_make_fourteen() {
    let mut most = 0;
    for seed in 1..=30 {
        walk("eiffel-tower", seed, 200, |_, _, after| {
            let fits = |_: Place, card: Face, _: Place, pile: &[Face]| {
                card.0 + pile[pile.len() - 1].0 == 14
            };
            assert_eq!(legal(after), single_moves(after, &[WASTE], &[COLUMN], fits));
            most = most.max(count(after, Tableau));
        });
    }
    assert!(most > 40, "{most}");
}

#[test]
fn right_and_left_can_end_by_taking_every_match() {
    let mut won = 0;
    for seed in 1..=60 {
        let mut game = start("right-and-left", seed);
        for _ in 0..4_000 {
            let actions = game.legal_actions();
            let pair = actions.iter().find(|a| matches!(a, Action::Pair(..)));
            let tops: Vec<_> = piles(&game, Tableau);
            let equal =
                matches!((tops[0].last(), tops[1].last()), (Some(a), Some(b)) if a.0 == b.0);
            assert_eq!(pair.is_some(), equal);
            game.apply(*pair.unwrap_or(&actions[0])).unwrap();
            if game.is_won() {
                assert_eq!(count(&game, Discard), 104);
                won += 1;
                break;
            }
        }
    }
    assert!(won > 10, "{won}");
}

#[test]
fn eight_rows_go_on_in_suit() {
    for (id, first, loose_aces) in [
        ("double-montana", 2, false),
        ("double-blue-moon", 1, false),
        ("double-red-moon", 1, false),
        ("paganini-ii", 1, true),
    ] {
        let (mut moves, mut redeals) = (0, 0);
        let width = if first == 2 { 13 } else { 14 };
        for seed in 1..=10 {
            let left = piles(&start(id, seed), Tableau);
            let at_left = left
                .iter()
                .step_by(width)
                .filter(|p| !p.is_empty() && p[0].0 == 1);
            assert_eq!(
                at_left.count(),
                if first == 2 || loose_aces { 0 } else { 8 },
                "{id}"
            );
            walk(id, seed, 200, |_, action, after| {
                let table = piles(after, Tableau);
                let fits = |_: Place, card: Face, to: Place, pile: &[Face]| {
                    let free = pile.is_empty();
                    match to.1 % width {
                        0 => free && card.0 == first,
                        _ => {
                            let left = table[to.1 - 1].last();
                            free && left.is_some_and(|l| l.1 == card.1 && l.0 + 1 == card.0)
                        }
                    }
                };
                let ours = single_moves(after, &[COLUMN], &[COLUMN], fits);
                assert_eq!(legal(after), ours, "{id} {seed}");
                moves += 1;
                redeals += usize::from(action == Action::Redeal);
            });
        }
        assert!(moves > 50, "{id}");
        assert_eq!(redeals > 0, id != "paganini-ii", "{id}");
    }
}

#[test]
fn only_the_called_card_changes_places() {
    let mut turns = 0;
    for seed in 1..=10 {
        walk("pas-de-deux", seed, 300, |before, action, after| {
            let called = |game: &RuleGame| piles(game, Waste)[0].last().copied();
            let (old, new) = (piles(before, Tableau), piles(after, Tableau));
            for (from, _, to) in legal(after) {
                assert_eq!(new[from.1].last().copied(), called(after));
                assert!(from.1 % 13 == to.1 % 13 || from.1 / 13 == to.1 / 13);
            }
            let moved: Vec<_> = (0..52).filter(|&at| old[at] != new[at]).collect();
            if let Action::Move { .. } = action {
                assert_eq!(moved.len(), 2);
                assert_eq!(old[moved[0]], new[moved[1]]);
                assert_eq!(old[moved[1]], new[moved[0]]);
                turns += 1;
            } else {
                assert!(moved.is_empty());
            }
            let seen = count(after, Waste);
            assert_eq!(seen + count(after, Stock), 52);
            assert!(seen == 0 || legal(after).len() == 15 || count(after, Stock) == 0);
        });
        let table = piles(&start("pas-de-deux", seed), Tableau).concat();
        let all: std::collections::HashSet<_> = table.iter().collect();
        assert_eq!(all.len(), 52);
    }
    assert!(turns > 200, "{turns}");
}

/// Cards out of the way, or in order on the rows.
fn worth(game: &RuleGame) -> i64 {
    let table = piles(game, Tableau);
    match game.spec().id.as_str() {
        "eiffel-tower" => count(game, Tableau) as i64,
        "double-dolphin" => 20 * count(game, Foundation) as i64 - count(game, Cell) as i64,
        "double-montana" | "double-blue-moon" | "double-red-moon" => game.cards_home() as i64,
        // Sets need cards from several piles, so none may stay high.
        "the-lucky-number" | "triple-alliance-two-decks" => {
            let square = |pile: &Vec<Face>| (pile.len() * pile.len()) as i64;
            let in_use = table.iter().filter(|pile| !pile.is_empty()).count() as i64;
            let high: i64 = table.iter().map(square).sum();
            20 * count(game, Foundation) as i64 + 10 * in_use - high
        }
        _ => {
            let gone = count(game, Foundation) + count(game, Discard);
            let left = 12 * count(game, Tableau) + count(game, Stock);
            20 * gone as i64 - left as i64
        }
    }
}

#[test]
fn games_are_won_by_a_search() {
    for (id, seed, width) in [
        ("double-golf", 1, 6),
        ("double-putt", 1, 6),
        ("double-uintah", 1, 6),
        ("eiffel-tower", 1, 6),
        ("double-montana", 3, 6),
        ("double-blue-moon", 3, 6),
        ("double-red-moon", 1, 6),
        ("right-and-left", 1, 6),
        ("the-lucky-number", 3, 20),
        ("three-fir-trees", 5, 6),
        ("kings-way", 6, 6),
        ("double-nestor", 6, 6),
        ("monte-carlo-two-decks", 9, 6),
        ("triple-alliance-two-decks", 30, 20),
        ("double-dolphin", 115, 20),
    ] {
        let won = first_win(start(id, seed), 900, width, worth);
        assert!(won.is_some(), "{id}");
    }
}
