//! Columns that begin or end with a card of one rank, and packs that a turned card
//! opens, against their rules written again.

mod shared;

use shared::table::{count, legal, piles, single_moves, stock, walk, Face};
use shared::{first_win, start};
use solgame_core::engine::{assist::hints, Action, Game as _, RuleGame, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Foundation, Stock, Tableau, Waste};

/// The ranks of a foundation, whether it waits for the column below it, and whether
/// for the suit of that column.
type Home = (&'static [u8], bool, bool);

struct Heads {
    id: &'static str,
    head: u8,
    queens_aside: bool,
    /// One row of eight for each.
    homes: &'static [Home],
    builds_down: bool,
    /// The columns take nothing before the stock is empty.
    waits: bool,
}

const TO_JACK: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const TO_QUEEN: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
const UP: &[u8] = &[6, 7, 8, 9, 10, 11];
const DOWN: &[u8] = &[5, 4, 3, 2, 1, 13];

const INTRIGUE: Heads = Heads {
    id: "intrigue",
    head: 12,
    queens_aside: false,
    homes: &[(UP, false, false), (DOWN, false, false)],
    builds_down: false,
    waits: true,
};

const DEALT_ONE_BY_ONE: [Heads; 5] = [
    Heads {
        id: "salic-law",
        head: 13,
        queens_aside: true,
        homes: &[(TO_JACK, true, false)],
        waits: false,
        ..INTRIGUE
    },
    Heads {
        id: "faerie-queen",
        head: 13,
        homes: &[(TO_QUEEN, false, false)],
        builds_down: true,
        ..INTRIGUE
    },
    INTRIGUE,
    Heads {
        id: "laggard-lady",
        homes: &[(UP, true, false), (DOWN, true, false)],
        ..INTRIGUE
    },
    Heads {
        id: "glencoe",
        homes: &[(UP, true, true), (DOWN, true, true)],
        ..INTRIGUE
    },
];

#[test]
fn a_head_starts_the_next_column_and_stays() {
    for game in DEALT_ONE_BY_ONE {
        let id = game.id;
        let aside = if game.queens_aside { 8 } else { 0 };
        let opening = start(id, 1);
        assert_eq!(count(&opening, Tableau), 1);
        assert_eq!(count(&opening, Stock), 103 - aside);
        let (mut started, mut on_heads) = (0, 0);
        for seed in 1..=12 {
            walk(id, seed, 400, |before, action, after| {
                let columns = piles(before, Tableau);
                let left = stock(before);
                let expected = single_moves(
                    before,
                    &[("column", Tableau)],
                    &[("column", Tableau), ("home", Foundation)],
                    |(_, from), card, (to, at), pile| {
                        if columns[from].len() == 1 {
                            return false;
                        }
                        if to == "column" {
                            return !(pile.is_empty() || game.waits && !left.is_empty())
                                && (pile.len() == 1
                                    || game.builds_down && pile.last().unwrap().0 == card.0 + 1);
                        }
                        let Some(at) = at.checked_sub(aside) else {
                            return false;
                        };
                        let (ranks, over, in_suit) = game.homes[at / 8];
                        ranks.get(pile.len()) == Some(&card.0)
                            && (!over || !pile.is_empty() || !columns[at % 8].is_empty())
                            && (!in_suit || !pile.is_empty() || columns[at % 8][0].1 == card.1)
                    },
                );
                assert_eq!(legal(before), expected, "{id} {seed}");
                assert_eq!(before.can_apply(Action::DealRow), !left.is_empty(), "{id}");
                let mut columns = columns;
                match action {
                    Action::DealRow => {
                        let begun = columns.iter().filter(|pile| !pile.is_empty()).count();
                        let starts = left[0].0 == game.head;
                        started += usize::from(starts);
                        columns[if starts { begun } else { begun - 1 }].push(left[0]);
                        assert_eq!(piles(after, Tableau), columns, "{id} {seed}");
                    }
                    Action::Move { to, .. } => {
                        let zones = before.spec().zones_of(Tableau);
                        let at = zones.iter().position(|&zone| zone == to);
                        on_heads += usize::from(at.is_some_and(|at| columns[at].len() == 1));
                    }
                    _ => unreachable!(),
                }
            });
        }
        assert!(started > 20 && on_heads > 0, "{id}: {started} {on_heads}");
    }
}

/// The game, the first and the last rank of its foundations and how many cards they take.
const ALL_DEALT: [(&str, u8, usize); 3] = [("kentish", 1, 13), ("xerxes", 9, 6), ("zingara", 7, 8)];

#[test]
fn a_rank_divides_the_whole_deck_into_columns() {
    for (id, first, size) in ALL_DEALT {
        let (mut sent, mut runs, mut empty) = (0, 0, 0);
        for seed in 1..=30 {
            let opening = start(id, seed);
            let (columns, homes) = (piles(&opening, Tableau), piles(&opening, Foundation));
            assert_eq!(count(&opening, Tableau) + homes.concat().len(), 8 * size);
            assert!(!opening.has_hidden_cards());
            if id == "kentish" {
                let ends_in_ace = |pile: &Vec<Face>| {
                    let ace = pile.iter().position(|card| card.0 == 1);
                    ace == pile.len().checked_sub(1)
                };
                assert!(columns.iter().all(ends_in_ace), "{seed}");
                assert!(homes.concat().is_empty());
            } else {
                empty += columns.iter().filter(|pile| pile.is_empty()).count();
                sent += homes.concat().len() - 8;
                for pile in homes {
                    let ranks: Vec<_> = pile.iter().map(|card| card.0).collect();
                    assert!([7, 8, 9][usize::from(first - 7)..].starts_with(&ranks));
                }
                // The first column is dealt under one foundation, which takes what it can.
                let mut top = first;
                for card in &columns[0] {
                    assert!(id == "xerxes" || card.0 != 8 || top > 7);
                    top = top.max(card.0.min(8));
                }
            }
            walk(id, seed, 60, |before, _, _| {
                let columns = piles(before, Tableau);
                let mut expected = single_moves(
                    before,
                    &[("column", Tableau)],
                    &[("home", Foundation)],
                    |_, card, _, pile| match pile.last() {
                        None => card.0 == first,
                        Some(top) => pile.len() < size && card.0 == top.0 % 13 + 1,
                    },
                );
                for (a, source) in columns.iter().enumerate() {
                    let linked = |two: &&[Face]| two[0].0 == two[1].0 + 1;
                    let run = 1 + source.windows(2).rev().take_while(linked).count();
                    let longest = if id == "kentish" { run } else { 1 };
                    for length in 1..=longest.min(source.len()) {
                        let card = source[source.len() - length];
                        for (b, pile) in columns.iter().enumerate().filter(|&(b, _)| a != b) {
                            let fits = pile
                                .last()
                                .is_none_or(|top| id == "kentish" && top.0 == card.0 + 1);
                            if fits {
                                runs += usize::from(length > 1);
                                expected.insert((("column", a), length, ("column", b)));
                            }
                        }
                    }
                }
                assert_eq!(legal(before), expected, "{id} {seed}");
            });
        }
        assert_eq!((runs > 0, sent > 0), (id == "kentish", id == "zingara"));
        assert_eq!(empty > 0, id != "kentish", "{id}");
    }
}

/// The cards turned at a time in each pass of Matriarchy.
const TURNED: [usize; 18] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 11, 10, 9, 8, 7, 6, 5];

#[test]
fn matriarchy_turns_another_number_of_cards_in_each_pass() {
    let mut game = start("matriarchy", 1);
    assert_eq!(count(&game, Waste), 2);
    assert_eq!(count(&game, Foundation), 8);
    let mut passes = 0;
    // Without a single move, ten redeals are all there is.
    while game.can_apply(Action::Draw) {
        let (left, waste) = (stock(&game), piles(&game, Waste).concat());
        let number = TURNED[passes];
        assert_eq!(usize::from(game.cards_per_draw()), number);
        game.apply(Action::Draw).unwrap();
        let mut cards = waste;
        cards.extend(left.iter().take(number));
        let mut turned = number;
        let expected = if left.len() >= number || passes == 10 {
            turned = turned.min(left.len());
            cards
        } else {
            passes += 1;
            cards[..number - left.len()].to_vec()
        };
        assert_eq!(piles(&game, Waste).concat(), expected);
        assert_eq!(usize::from(game.redeals_used()), passes);
        assert_eq!(game.waste_fan(), turned.min(expected.len()));
    }
    assert_eq!((passes, count(&game, Stock)), (10, 0));
}

/// Play the waste whenever it fits and shift cards between foundations now and then.
fn play_whatever_fits(seed: u64, mut look: impl FnMut(&RuleGame)) -> bool {
    let mut game = start("matriarchy", seed);
    for step in 0.. {
        if game.is_won() {
            break;
        }
        look(&game);
        let actions = game.legal_actions();
        let waste = game.spec().first_of(Waste);
        let plays =
            |action: &&Action| matches!(action, Action::Move { from, .. } if Some(*from) == waste);
        let action = actions.iter().find(plays).or_else(|| {
            let shifts = actions.len().saturating_sub(1);
            let shift = step % 3 == 0 && shifts > 0;
            let at = if shift { step / 3 % shifts } else { shifts };
            actions.get(at)
        });
        let Some(&action) = action.filter(|_| step < 1500) else {
            break;
        };
        game.apply(action).unwrap();
    }
    game.is_won()
}

#[test]
fn matriarchy_grows_on_queens_and_kings() {
    let mut most = 10;
    for seed in 1..=20 {
        let look = |before: &RuleGame| {
            let homes = piles(before, Foundation);
            let expected = single_moves(
                before,
                &[("waste", Waste), ("home", Foundation)],
                &[("home", Foundation)],
                |_, card, (_, at), pile| {
                    let suit = at % 4;
                    let next = match (at < 8, pile.len()) {
                        (true, held) => 12 - held as u8,
                        (false, 0) => 13,
                        (false, held) => held as u8,
                    };
                    card == (next, suit) && pile.len() < 12
                },
            );
            assert_eq!(legal(before), expected, "{seed}");
            let full: usize = (0..4)
                .map(|suit| {
                    let height = |at: usize| homes[suit + at].len();
                    let (down, up) = ([height(0), height(4)], [height(8), height(12)]);
                    let all: usize = down.iter().chain(&up).sum();
                    let one = down.iter().max().unwrap() + up.iter().max().unwrap() >= 13;
                    if all == 26 {
                        2
                    } else {
                        usize::from(one)
                    }
                })
                .sum();
            let limit = usize::from(before.redeal_limit().unwrap());
            assert_eq!(limit, (10 + full).min(17), "{seed}");
            most = most.max(limit);
        };
        play_whatever_fits(seed, look);
    }
    assert!(most > 12, "{most}");
}

#[test]
fn a_turned_card_opens_the_pack_of_its_rank() {
    let mut buried = 0;
    for seed in 1..=20 {
        let opening = start("laras-game", seed);
        let packs = piles(&opening, Tableau);
        // Deal it again and count the cards that go to the stock.
        let (mut table, mut extra) = (0, 0);
        'deal: for round in 0.. {
            for (at, pack) in packs.iter().enumerate() {
                let Some(card) = pack.get(round) else {
                    break 'deal;
                };
                table += 1;
                extra += usize::from(usize::from(card.0) == at + 1)
                    + usize::from(card.0 > 10)
                    + if card.0 == 1 { 2 } else { 0 }
                    + if at == 12 { 2 } else { 0 };
                extra = extra.min(104 - table);
            }
        }
        assert_eq!(count(&opening, Tableau), table, "{seed}");
        assert_eq!((count(&opening, Stock), table + extra), (extra, 104));

        let mut open = None;
        walk("laras-game", seed, 400, |before, action, after| {
            let packs = piles(before, Tableau);
            let homes = piles(before, Foundation);
            let takes = |at: usize, card: Face| {
                let held = homes[at].len() as u8;
                let next = if at < 4 { held + 1 } else { 13 - held };
                held < 13 && card == (next, at % 4)
            };
            let mut expected = BTreeSet::new();
            for (at, pack) in packs.iter().enumerate() {
                for (index, &card) in pack.iter().enumerate() {
                    let last = index + 1 == pack.len();
                    for home in (0..8).filter(|&home| takes(home, card)) {
                        if last || open == Some(at) {
                            buried += usize::from(!last);
                            expected.insert((at, index, home));
                        }
                    }
                }
            }
            let spec = before.spec();
            let at = |zone, role| spec.zones_of(role).iter().position(|&z| z == zone).unwrap();
            let allowed = before.legal_actions().into_iter().filter_map(|action| {
                let (from, index, to) = match action {
                    Action::Move { from, to, .. } => (from, before.zone(from).len() - 1, to),
                    Action::ExtractBuried { from, index, to } => (from, index.into(), to),
                    _ => return None,
                };
                Some((at(from, Tableau), index, at(to, Foundation)))
            });
            assert_eq!(allowed.collect::<BTreeSet<_>>(), expected, "{seed}");
            if action == Action::DealRow {
                let next = stock(before)[0];
                let pack = usize::from(next.0) - 1;
                let mut packs = packs;
                packs[pack].insert(0, next);
                assert_eq!(piles(after, Tableau), packs, "{seed}");
                open = Some(pack);
            }
        });
    }
    assert!(buried > 100, "{buried}");
}

#[test]
fn a_hint_plays_from_the_open_pack_before_it_closes() {
    let mut buried = 0;
    for seed in 1..=20 {
        walk("laras-game", seed, 200, |before, _, _| {
            let mut actions = before.legal_actions().into_iter();
            if actions.any(|action| matches!(action, Action::ExtractBuried { .. })) {
                buried += 1;
                assert_ne!(hints(before)[0], Action::DealRow, "{seed}");
            }
        });
    }
    assert!(buried > 20, "{buried}");
}

fn worth(game: &RuleGame) -> i64 {
    let columns = piles(game, Tableau);
    let deep = |pile: &Vec<Face>| pile.len().saturating_sub(1) as i64;
    let short = columns.iter().filter(|pile| pile.len() < 2).count() as i64;
    12 * count(game, Foundation) as i64 - columns.iter().map(deep).max().unwrap_or(0) + 6 * short
}

#[test]
fn every_game_can_be_won() {
    let found = [
        ("salic-law", 1),
        ("faerie-queen", 3),
        ("intrigue", 1),
        ("laggard-lady", 1),
        ("glencoe", 1),
        ("kentish", 16),
        ("xerxes", 1),
        ("zingara", 7),
        ("laras-game", 1),
    ];
    std::thread::scope(|scope| {
        for (id, seed) in found {
            scope.spawn(move || {
                let won = first_win(start(id, seed), 500, 8, worth);
                assert!(won.is_some(), "no win in {id}");
            });
        }
    });
    assert!(play_whatever_fits(2, |_| ()));
}
