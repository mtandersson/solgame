//! The turns that only some relatives of Spider have, as they are played.

mod shared;

use shared::table::{count, piles, place, stock, walk, Face};
use shared::{first_win, start};
use solgame_core::engine::assist::safe_foundation_action;
use solgame_core::engine::{Action, ColourRule, Link, RankStep, RuleGame, SuitRule, ZoneRole};
use solgame_core::{Card, Rank, Suit};
use ZoneRole::{Foundation, Stock, Tableau};

/// Clubs are 0, diamonds 1, hearts 2 and spades 3.
fn red(card: Face) -> bool {
    card.1 == 1 || card.1 == 2
}

/// Cards at home and suited pairs by two.
fn order(game: &RuleGame) -> i64 {
    let columns = piles(game, Tableau);
    let gaps = columns.iter().filter(|column| column.is_empty()).count();
    let by_two = |two: &&[Face]| two[0].0 == two[1].0 + 2;
    let in_suit = |two: &&[Face]| by_two(two) && two[0].1 == two[1].1;
    let pairs = |fits: &dyn Fn(&&[Face]) -> bool| -> usize {
        let of = |column: &Vec<Face>| column.windows(2).filter(|two| fits(two)).count();
        columns.iter().map(of).sum()
    };
    let points = 60 * count(game, Foundation) + 8 * pairs(&in_suit) + 3 * pairs(&by_two);
    (points + 5 * count(game, Stock) + 20 * gaps) as i64 / 4
}

/// In the search every board is looked at, so all runs that go home are seen.
fn runs_home(seed: u64) -> Vec<Vec<Face>> {
    let mut sent = Vec::new();
    let sent_now = std::cell::RefCell::new(&mut sent);
    let look = |game: &RuleGame| {
        for home in piles(game, Foundation) {
            if !home.is_empty() && !sent_now.borrow().contains(&home) {
                sent_now.borrow_mut().push(home);
            }
        }
        aces_together(game)
    };
    first_win(start("the-jolly-roger", seed), 400, 20, look);
    sent
}

/// The whole stock on the table, Aces of one colour on each other, and few cards on
/// any Ace.
fn aces_together(game: &RuleGame) -> i64 {
    let homes = piles(game, Foundation);
    let sent = homes.iter().filter(|home| home.len() == 4).count() as i64;
    let mut points = order(game) + 200 * sent - 3 * count(game, Stock) as i64;
    for faces in piles(game, Tableau) {
        for at in (0..faces.len()).filter(|&at| faces[at].0 == 1) {
            let on_it = &faces[at + 1..];
            let pair = |next: &&Face| next.0 == 1 && red(**next) == red(faces[at]);
            points += 40 * on_it.iter().take(1).filter(pair).count() as i64;
            points -= 4 * on_it.iter().filter(|card| card.0 != 1).count() as i64;
        }
    }
    points
}

#[test]
fn runs_of_six_and_four_aces_go_home() {
    let (mut sixes, mut aces) = (0, 0);
    for seed in 1..=3 {
        for run in runs_home(seed) {
            if run[0].0 == 1 {
                aces += 1;
                assert_eq!(run.len(), 4);
                assert!(run
                    .iter()
                    .all(|&card| card.0 == 1 && red(card) == red(run[0])));
            } else {
                sixes += 1;
                let ranks: Vec<_> = run.iter().map(|card| card.0).collect();
                let first = ranks[0];
                assert!(first >= 12, "{run:?}");
                assert_eq!(ranks, (0..6).map(|i| first - 2 * i).collect::<Vec<_>>());
                assert!(run.iter().all(|card| card.1 == run[0].1));
            }
        }
    }
    assert!(sixes > 0 && aces > 0, "{sixes} {aces}");
}

#[test]
fn the_hidden_cards_of_a_bebop_column_go_to_the_others() {
    let mut scattered = 0;
    for seed in 1..=60 {
        walk("bebop", seed, 300, |before, action, after| {
            if let Some(Action::Move { from, .. }) = safe_foundation_action(before) {
                let below = before.zone(from).iter().rev().nth(1);
                assert!(below.is_none_or(|card| card.face_up));
            }
            let Action::Move {
                from,
                count: size,
                to,
            } = action
            else {
                return;
            };
            let mut columns = piles(before, Tableau);
            let (from, to) = (place(before, from), place(before, to));
            let mut run = Vec::new();
            let mut left_hidden = false;
            if from.0 == "column" {
                let rest = columns[from.1].len() - usize::from(size);
                run = columns[from.1].split_off(rest);
                let zone = before.spec().zones_of(Tableau)[from.1];
                left_hidden = rest > 0 && !before.zone(zone)[rest - 1].face_up;
            } else {
                run.extend(piles(before, Foundation)[from.1].last());
            }
            if to.0 == "column" {
                columns[to.1].extend(run);
            }
            if left_hidden {
                scattered += 1;
                let mut hidden = std::mem::take(&mut columns[from.1]);
                assert_eq!(hidden.len(), 7);
                for (_, column) in columns
                    .iter_mut()
                    .enumerate()
                    .filter(|(at, _)| *at != from.1)
                {
                    column.extend(hidden.pop());
                }
                columns[from.1] = stock(before).into_iter().take(8).collect();
                let zone = after.spec().zones_of(Tableau)[from.1];
                let faces: Vec<_> = after.zone(zone).iter().map(|card| card.face_up).collect();
                let open = |i| i == 7;
                let expected = (0..faces.len()).map(open).collect::<Vec<_>>();
                assert_eq!(faces, expected);
            }
            assert_eq!(piles(after, Tableau), columns);
        });
    }
    assert!(scattered > 10, "{scattered}");
}

#[test]
fn a_foundation_can_go_on_with_the_next_suit() {
    let up = Link {
        rank: RankStep::AscendingSuitAfterSuit,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let mut cards = [Suit::Clubs, Suit::Spades, Suit::Hearts, Suit::Diamonds]
        .into_iter()
        .flat_map(|suit| Rank::ALL.map(|rank| Card { rank, suit }));
    let first = cards.next().unwrap();
    let last = cards.fold(first, |below, card| {
        let next = Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.map(|rank| Card { rank, suit }));
        assert_eq!(
            next.filter(|&next| up.holds(next, below))
                .collect::<Vec<_>>(),
            [card]
        );
        card
    });
    assert!(up.holds(first, last));
}
