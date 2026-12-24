//! Games in which cards are taken off a table, against their rules written again.

mod shared;

use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneId, ZoneRole};
use ZoneRole::{Cell, Discard, Foundation, Reserve, Stock, Tableau, Waste};

const GAMES: [&str; 9] = [
    "camelot",
    "cover",
    "crispy",
    "eight-cards",
    "hurricane",
    "quatorze",
    "russian-aces",
    "triple-alliance",
    "weddings",
];

/// The open cards of a role: the zone, its place in the role, and the card.
fn tops(game: &RuleGame, role: ZoneRole) -> Vec<(ZoneId, usize, u8, usize)> {
    let zones = game.spec().zones_of(role).into_iter().enumerate();
    zones
        .filter_map(|(at, zone)| {
            let card = game.zone(zone).last()?.card;
            Some((zone, at, card.rank.value(), card.suit as usize))
        })
        .collect()
}

fn count(game: &RuleGame, role: ZoneRole) -> usize {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&zone| game.zone(zone).len()).sum()
}

fn empty(game: &RuleGame, role: ZoneRole) -> Vec<(ZoneId, usize)> {
    let zones = game.spec().zones_of(role).into_iter().enumerate();
    zones
        .filter(|&(_, zone)| game.zone(zone).is_empty())
        .map(|(at, zone)| (zone, at))
        .collect()
}

/// Corner, top or bottom, side, or the middle of a square of four by four.
fn place(at: usize) -> char {
    let edge = |n| n == 0 || n == 3;
    match (edge(at / 4), edge(at % 4)) {
        (true, true) => 'c',
        (true, false) => 't',
        (false, true) => 's',
        (false, false) => 'm',
    }
}

/// Every legal move of the board. `clearing` says if cards may leave in Camelot, and
/// `draws` how often the ninth of the Eight Cards was turned up.
fn expected(id: &str, game: &RuleGame, clearing: bool, draws: usize) -> Vec<Action> {
    let mut actions = Vec::new();
    let mut open = tops(game, Tableau);
    open.extend(tops(game, Reserve));
    if id == "eight-cards" {
        open.extend(tops(game, Waste));
    }
    let gaps = empty(game, Tableau);
    for (i, &(a, at, rank, suit)) in open.iter().enumerate() {
        for &(b, bt, other, mate) in &open[i + 1..] {
            let apart = (at / 5).abs_diff(bt / 5).max((at % 5).abs_diff(bt % 5));
            let pair = match id {
                "camelot" => clearing && rank + other == 10,
                "cover" => suit == mate,
                "crispy" => rank == other && rank <= 10,
                "eight-cards" => rank + other == 11,
                "hurricane" => rank + other == 14,
                "quatorze" => rank + other == 14 && (at / 5 == bt / 5 || at % 5 == bt % 5),
                "weddings" => rank == other && apart == 1,
                _ => false,
            };
            if pair {
                actions.push(Action::Pair(a.min(b), a.max(b)));
            }
        }
        let high = |rank: u8| (rank + 11) % 13;
        let alone = match id {
            "camelot" => clearing && rank == 10,
            "eight-cards" => rank > 10,
            "russian-aces" => open.iter().any(|o| o.3 == suit && high(o.2) > high(rank)),
            _ => false,
        };
        if alone {
            actions.push(Action::Remove(a));
        }
        let mut go = |to| {
            actions.push(Action::Move {
                from: a,
                count: 1,
                to,
            });
        };
        if id == "crispy" {
            let home = match rank {
                11 => 'c',
                12 => 's',
                13 => 't',
                _ => ' ',
            };
            let there = gaps.iter().filter(|&&(_, at)| place(at) == home);
            there.for_each(|&(to, _)| go(to));
        }
        if id == "russian-aces" {
            gaps.iter().for_each(|&(to, _)| go(to));
        }
        if id == "triple-alliance" {
            let mut ranks: Vec<_> = tops(game, Cell).iter().map(|cell| cell.2).collect();
            ranks.push(rank);
            let runs = (0..13_u8).map(|low| [low, (low + 1) % 13, (low + 2) % 13]);
            let fits = |run: [u8; 3]| {
                let held = |card: &u8| ranks.iter().filter(|r| *r % 13 == *card).count();
                run.iter().map(held).sum::<usize>() == ranks.len()
                    && run.iter().all(|card| held(card) <= 1)
            };
            if runs.into_iter().any(fits) {
                empty(game, Cell).iter().for_each(|&(to, _)| go(to));
            }
        }
    }
    if id == "camelot" {
        for (from, _, rank, _) in tops(game, Waste) {
            for &(to, at) in &gaps {
                if rank <= 10 || place(at) == ['s', 't', 'c'][usize::from(rank) - 11] {
                    actions.push(Action::Move { from, count: 1, to });
                }
            }
        }
    }
    let stock = count(game, Stock);
    match id {
        "crispy" if stock > 0 && !gaps.is_empty() => actions.push(Action::Fill),
        "weddings" => {
            let below = |&(_, at): &(ZoneId, usize)| {
                let full = |at| gaps.iter().all(|gap| gap.1 != at);
                stock > 0 || (at + 5..25).step_by(5).any(full)
            };
            if gaps.iter().any(below) {
                actions.push(Action::Fill);
            }
        }
        "eight-cards" if stock > 0 && draws < 2 && count(game, Waste) == 0 => {
            actions.push(Action::Draw);
        }
        "russian-aces" if stock > 0 => actions.push(Action::DealRow),
        _ => {}
    }
    actions
}

fn sorted(mut actions: Vec<Action>) -> Vec<String> {
    let mut names: Vec<_> = actions.drain(..).map(|a| format!("{a:?}")).collect();
    names.sort();
    names
}

fn won(id: &str, game: &RuleGame) -> bool {
    let gone = count(game, Discard);
    match id {
        "camelot" => gone == 40,
        "cover" | "russian-aces" => gone == 48,
        "crispy" => {
            gone == 40
                && tops(game, Tableau)
                    .iter()
                    .all(|&(_, at, rank, _)| place(at) == ['c', 's', 't'][usize::from(rank) - 11])
        }
        "triple-alliance" => count(game, Foundation) == 51,
        _ => gone == 52,
    }
}

#[test]
fn every_move_follows_the_rules() {
    for id in GAMES {
        for seed in 1..=12 {
            let mut game = start(id, seed);
            let (mut clearing, mut draws) = (false, 0);
            for step in 0..90_usize {
                // Three cards never stay in the cells.
                assert!(count(&game, Cell) < 3);
                assert_eq!(count(&game, Foundation) % 3, 0);
                assert_eq!(game.is_won(), won(id, &game), "{id} {seed}");
                let expected = if game.is_won() {
                    Vec::new()
                } else {
                    expected(id, &game, clearing, draws)
                };
                let legal = game.legal_actions();
                assert_eq!(
                    sorted(legal.clone()),
                    sorted(expected),
                    "{id} {seed} {step}"
                );
                // Cards that can leave go first, as random play gets nowhere.
                let leaves = |a: &&Action| matches!(a, Action::Pair(..) | Action::Remove(_));
                let pairs: Vec<_> = legal.iter().filter(leaves).copied().collect();
                let from = if pairs.is_empty() { legal } else { pairs };
                let Some(&action) = from.get(step * 31 % from.len().max(1)) else {
                    break;
                };
                game.apply(action).unwrap();
                draws += usize::from(action == Action::Draw);
                let used_up = count(&game, Stock) + count(&game, Waste) == 0;
                clearing = !matches!(action, Action::Move { .. }) && clearing
                    || empty(&game, Tableau).is_empty()
                    || used_up;
            }
        }
    }
}

/// Rank and suit.
type Face = (u8, usize);

/// The ranks and suits on the places of the square, and the stock from the top.
fn table(game: &RuleGame, width: usize) -> (Vec<Option<Face>>, Vec<Face>) {
    let mut places = vec![None; width * width];
    for (_, at, rank, suit) in tops(game, Tableau) {
        places[at] = Some((rank, suit));
    }
    let stock = game.zone(game.spec().first_of(Stock).unwrap());
    let cards = stock.iter().rev();
    let stock = cards.map(|s| (s.card.rank.value(), s.card.suit as usize));
    (places, stock.collect())
}

#[test]
fn gaps_are_filled_as_the_game_says() {
    for (id, width) in [("quatorze", 5), ("weddings", 5), ("crispy", 4)] {
        for seed in 1..=12 {
            let mut game = start(id, seed);
            for step in 0..60_usize {
                let legal = game.legal_actions();
                let leaves = |a: &&Action| matches!(a, Action::Pair(..));
                let action = match legal.iter().find(leaves) {
                    Some(&pair) if step % 4 > 0 || id == "quatorze" => pair,
                    _ if legal.contains(&Action::Fill) => Action::Fill,
                    _ => break,
                };
                let (mut places, mut stock) = table(&game, width);
                if let Action::Pair(a, b) = action {
                    for zone in [a, b] {
                        let zones = game.spec().zones_of(Tableau);
                        places[zones.iter().position(|&z| z == zone).unwrap()] = None;
                    }
                }
                if action == Action::Fill && id == "weddings" {
                    for column in 0..width {
                        let spots: Vec<_> = (column..places.len()).step_by(width).collect();
                        let held: Vec<_> = spots.iter().filter_map(|&at| places[at]).collect();
                        for (row, &at) in spots.iter().enumerate() {
                            places[at] = held.get(row).copied();
                        }
                    }
                }
                if action == Action::Fill || id == "quatorze" {
                    for place in places.iter_mut().filter(|place| place.is_none()) {
                        if !stock.is_empty() {
                            *place = Some(stock.remove(0));
                        }
                    }
                    if id == "quatorze" {
                        let held: Vec<_> = places.iter().flatten().copied().collect();
                        places = (0..25).map(|at| held.get(at).copied()).collect();
                    }
                }
                game.apply(action).unwrap();
                assert_eq!(table(&game, width), (places, stock), "{id} {seed}");
            }
        }
    }
}

#[test]
fn a_deal_goes_to_the_empty_columns_first() {
    let mut game = start("russian-aces", 1);
    let heights = |game: &RuleGame| -> Vec<usize> {
        let zones = game.spec().zones_of(Tableau);
        zones.iter().map(|&zone| game.zone(zone).len()).collect()
    };
    let mut seen = [false; 2];
    for _ in 0..80 {
        let legal = game.legal_actions();
        let before = heights(&game);
        let stock = count(&game, Stock);
        let removal = legal.iter().find(|a| matches!(a, Action::Remove(_)));
        let Some(&action) = removal.or(legal.iter().find(|a| **a == Action::DealRow)) else {
            break;
        };
        game.apply(action).unwrap();
        if action == Action::DealRow {
            let gaps = before.contains(&0);
            seen[usize::from(gaps)] = true;
            let mut left = stock;
            let expected: Vec<_> = before
                .iter()
                .map(|&height| {
                    let gets = left > 0 && (!gaps || height == 0);
                    left -= usize::from(gets);
                    height + usize::from(gets)
                })
                .collect();
            assert_eq!(heights(&game), expected);
        }
    }
    assert_eq!(seen, [true; 2]);
}

/// Whether the cards left are runs of three ranks and one card more, wherever they
/// lie. The ranks alone say how many runs start at each rank.
fn splits_into_runs(game: &RuleGame) -> bool {
    let mut left = [0_i32; 13];
    let zones = [game.spec().zones_of(Tableau), game.spec().zones_of(Cell)].concat();
    for state in zones.into_iter().flat_map(|zone| game.zone(zone)) {
        left[usize::from(state.card.rank.value()) - 1] += 1;
    }
    (0..13).any(|last| {
        let mut cards = left;
        cards[last] -= 1;
        // A card of rank r + 3 and one of rank r + 2 share two of their three runs.
        let mut runs = [0; 13];
        for at in (0..12).map(|step| step * 3 % 13) {
            runs[(at + 3) % 13] = runs[at] + cards[(at + 3) % 13] - cards[(at + 2) % 13];
        }
        let missing = cards.iter().sum::<i32>() / 3 - runs.iter().sum::<i32>();
        missing % 13 == 0 && runs.iter().all(|run| run + missing / 13 >= 0)
    })
}

/// How promising a board of Weddings is. Cards never leave their columns, so two of a
/// rank must lie in the same column or side by side.
fn weddings_worth(game: &RuleGame) -> i64 {
    let mut open = tops(game, Tableau);
    open.sort_by_key(|&(_, at, rank, _)| (rank, at % 5));
    let stock = game.zone(game.spec().first_of(Stock).unwrap());
    let mut worth = 4 * count(game, Discard) as i64 - 4 * stock.len() as i64;
    for rank in 1..=13 {
        let mates: Vec<_> = open.iter().filter(|top| top.2 == rank).collect();
        for (i, a) in mates.iter().enumerate() {
            let near = |b: &&&(ZoneId, usize, u8, usize)| {
                (a.1 / 5).abs_diff(b.1 / 5) < 2 && (a.1 % 5).abs_diff(b.1 % 5) < 2
            };
            worth += 5 * mates[i + 1..].iter().filter(near).count() as i64;
        }
        let (mut i, mut alone) = (0, 0);
        while i < mates.len() {
            let pair = i + 1 < mates.len() && mates[i + 1].1 % 5 - mates[i].1 % 5 < 2;
            alone += i64::from(!pair);
            i += 1 + usize::from(pair);
        }
        let hidden = stock.iter().filter(|s| s.card.rank.value() == rank);
        worth -= 20 * (alone - hidden.count() as i64).max(0);
    }
    worth
}

#[test]
fn games_can_be_won() {
    for id in GAMES {
        let goal = |game: &RuleGame| {
            if id == "weddings" {
                return weddings_worth(game);
            }
            let gone = (count(game, Discard) + count(game, Foundation)) as i64;
            let settled = tops(game, Tableau)
                .iter()
                .filter(|&&(_, at, rank, _)| {
                    id == "crispy"
                        && rank > 10
                        && place(at) == ['c', 's', 't'][usize::from(rank) - 11]
                })
                .count() as i64;
            let edge = tops(game, Tableau)
                .iter()
                .filter(|top| id == "camelot" && top.2 <= 10 && place(top.1) != 'm')
                .count() as i64;
            if id == "triple-alliance" {
                let held = tops(game, Cell).len() as i64;
                let piles = tops(game, Tableau).len() as i64;
                // One order of the cells is enough.
                let in_order = empty(game, Cell).iter().all(|cell| cell.1 as i64 >= held);
                let hopeless = i64::from(!in_order || !splits_into_runs(game));
                return 10 * gone + 4 * held + piles - 1000 * hopeless;
            }
            4 * gone + 3 * settled - edge + 2 * count(game, Cell) as i64
        };
        let width = match id {
            "triple-alliance" | "weddings" => 300,
            _ => 60,
        };
        let won = (3..=30).find_map(|seed| first_win(start(id, seed), 160, width, goal));
        let game = won.unwrap_or_else(|| panic!("no win in {id}"));
        assert!(self::won(id, &game));
    }
}
