//! Columns that lie across each other, against their rules written again.

mod shared;

use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use std::collections::BTreeSet;

/// Rank from 1 to 13, suit, and whether it is open.
type Face = (u8, usize, bool);

/// A game and how wide its rows are, from the back to the front.
const GAMES: [(&str, &[usize]); 4] = [
    ("interlock", &[9, 10, 11]),
    ("guardian", &[3, 4, 5]),
    ("love-a-duck", &[9, 10, 11]),
    ("sarlacc", &[10, 11, 10, 11, 10]),
];

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<Face>> {
    let zones = game.spec().zones_of(role).into_iter();
    let face = |zone| -> Vec<Face> {
        let cards = game.zone(zone).iter();
        cards
            .map(|c| (c.card.rank.value(), c.card.suit as usize, c.face_up))
            .collect()
    };
    zones.map(face).collect()
}

/// The one or two columns of the next row that lie on this one.
fn covers(widths: &[usize], column: usize) -> Vec<usize> {
    let (mut row, mut place, mut next) = (0, column, 0);
    while place >= widths[row] {
        place -= widths[row];
        next += widths[row];
        row += 1;
    }
    next += widths[row];
    match widths.get(row + 1) {
        None => Vec::new(),
        // A wider row starts half a card further to the left.
        Some(&width) if width > widths[row] => vec![next + place, next + place + 1],
        Some(&width) => (place.saturating_sub(1)..=place)
            .filter(|&at| at < width && (at + 1 == place || at == place))
            .map(|at| next + at)
            .collect(),
    }
}

fn builds(low: Face, high: Face) -> bool {
    let red = |suit| suit == 1 || suit == 2;
    low.0 + 1 == high.0 && red(low.1) != red(high.1)
}

/// Moves as (from, how many cards, to): the role's letter and the place in it.
type Move = ((char, usize), usize, (char, usize));

fn expected(id: &str, widths: &[usize], game: &RuleGame) -> BTreeSet<Move> {
    let columns = piles(game, ZoneRole::Tableau);
    let cells = piles(game, ZoneRole::Cell);
    let homes = piles(game, ZoneRole::Foundation);
    let wastes = piles(game, ZoneRole::Waste);
    let free = cells.iter().filter(|cell| cell.is_empty()).count();
    let lies_on = |to: usize| -> Vec<usize> {
        let on = covers(widths, to).into_iter();
        on.filter(|&c| !columns[c].is_empty()).collect()
    };
    let mut moves = BTreeSet::new();
    let columns_for = |from: (char, usize), run: &[Face], whole: bool| {
        let mut to = Vec::new();
        for (at, column) in columns.iter().enumerate() {
            let on = lies_on(at);
            let drops = whole && on == [from.1] && from.0 == 't';
            if from == ('t', at) || !(on.is_empty() || drops) {
                continue;
            }
            let few = id != "sarlacc" || run.len() <= free + 1 || drops;
            let fits = match column.last() {
                Some(&top) => top.2 && builds(run[0], top),
                None => at < widths[0] && (id == "guardian" || run[0].0 == 13),
            };
            if few && fits {
                to.push(at);
            }
        }
        to
    };
    let sources = [('t', &columns), ('c', &cells), ('w', &wastes)];
    for (role, piles) in sources {
        for (at, pile) in piles.iter().enumerate() {
            let covered = role == 't' && !lies_on(at).is_empty();
            let Some(&top) = pile.last().filter(|top| top.2 && !covered) else {
                continue;
            };
            let from = (role, at);
            for (home, cards) in homes.iter().enumerate() {
                if top.1 == home && usize::from(top.0) == cards.len() + 1 {
                    moves.insert((from, 1, ('f', home)));
                }
            }
            if role == 't' {
                for (cell, _) in cells.iter().enumerate().filter(|(_, c)| c.is_empty()) {
                    moves.insert((from, 1, ('c', cell)));
                }
            }
            for count in 1..=if role == 't' { pile.len() } else { 1 } {
                let run = &pile[pile.len() - count..];
                let linked = run.windows(2).all(|two| builds(two[1], two[0]));
                if !run[0].2 || !(linked || id == "love-a-duck") {
                    break;
                }
                for to in columns_for(from, run, count == pile.len()) {
                    moves.insert((from, count, ('t', to)));
                }
            }
        }
    }
    moves
}

fn legal(game: &RuleGame) -> BTreeSet<Move> {
    let spec = game.spec();
    let name = |zone| {
        let role = spec.zones[usize::from(zone)].role;
        let letter = match role {
            ZoneRole::Tableau => 't',
            ZoneRole::Cell => 'c',
            ZoneRole::Waste => 'w',
            _ => 'f',
        };
        let zones = spec.zones_of(role);
        (letter, zones.iter().position(|z| z.0 == zone).unwrap())
    };
    let actions = game.legal_actions().into_iter();
    actions
        .filter_map(|action| match action {
            Action::Move { from, count, to } => Some((name(from.0), count.into(), name(to.0))),
            _ => None,
        })
        .collect()
}

#[test]
fn moves_follow_the_rules() {
    for (id, widths) in GAMES {
        let mut drops = 0;
        for seed in 1..=25 {
            let mut game = start(id, seed);
            for step in 0..150_usize {
                let expected = expected(id, widths, &game);
                assert_eq!(legal(&game), expected, "{id} {seed} {step}");
                let on = |to: usize| covers(widths, to);
                let drop = expected
                    .iter()
                    .find(|((role, from), _, (_, to))| *role == 't' && legal_drop(&on(*to), *from));
                drops += usize::from(drop.is_some());
                let actions = game.legal_actions();
                let Some(&action) = actions.get(step * 31 % actions.len().max(1)) else {
                    break;
                };
                game.apply(action).unwrap();
                // Cards of the wall turn up as soon as nothing lies on them.
                let columns = piles(&game, ZoneRole::Tableau);
                for (at, column) in columns.iter().enumerate() {
                    let free = covers(widths, at).iter().all(|&c| columns[c].is_empty());
                    assert!(column.last().is_none_or(|top| top.2 || !free));
                }
            }
        }
        assert!(drops > 0, "{id}");
    }
}

fn legal_drop(covers: &[usize], from: usize) -> bool {
    covers.contains(&from)
}

#[test]
fn the_wall_is_dealt_in_rows() {
    let heights = |id| -> Vec<usize> {
        let columns = piles(&start(id, 3), ZoneRole::Tableau);
        columns.iter().map(Vec::len).collect()
    };
    assert_eq!(heights("interlock"), [1; 30]);
    assert_eq!(heights("sarlacc"), [1; 52]);
    assert_eq!(heights("love-a-duck"), [vec![1; 19], vec![3; 11]].concat());
    let open: Vec<_> = piles(&start("guardian", 3), ZoneRole::Tableau)
        .iter()
        .map(|column| column[0].2)
        .collect();
    assert_eq!(open, [vec![false; 7], vec![true; 5]].concat());
}

#[test]
fn games_can_be_won() {
    for (id, widths) in GAMES {
        let worth = |game: &RuleGame| {
            let columns = piles(game, ZoneRole::Tableau);
            let homes = piles(game, ZoneRole::Foundation);
            let home: usize = homes.iter().map(Vec::len).sum();
            let covered = |at: usize| covers(widths, at).iter().any(|&c| !columns[c].is_empty());
            let held = (0..columns.len()).filter(|&at| !columns[at].is_empty() && covered(at));
            let runs = columns.iter().map(|column| {
                let linked = column.windows(2).filter(|two| builds(two[1], two[0]));
                linked.count()
            });
            let cells = piles(game, ZoneRole::Cell);
            let used = cells.iter().filter(|cell| !cell.is_empty()).count();
            let wasted = piles(game, ZoneRole::Stock).concat().len();
            10 * home as i64 - 6 * held.count() as i64 + 3 * runs.sum::<usize>() as i64
                - 4 * used as i64
                - (wasted == 0) as i64
        };
        let won = (1..=40).find_map(|seed| first_win(start(id, seed), 250, 60, worth));
        let game = won.unwrap_or_else(|| panic!("no win in {id}"));
        let homes = piles(&game, ZoneRole::Foundation);
        assert!(homes.iter().all(|home| home.len() == 13), "{id}");
    }
}
