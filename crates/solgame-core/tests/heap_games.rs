//! Openings and rules of the Strategy, Gnat, Auld Lang Syne and One234 relatives,
//! checked against rules written out here rather than against the specs.
use std::collections::{BTreeSet, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use solgame_core::engine::{
    registry, save::SaveGame, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::Card;

use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

/// Which card goes on a home: up in suit, up in any suit or up in one colour.
#[derive(Clone, Copy, PartialEq)]
enum Home {
    Suit,
    Any,
    Colour,
    /// Up in any suit round the corner, started by any card.
    Round,
    /// Up in suit round the corner, started by any card of the home's suit.
    FreeSuit,
    /// Up by one, two, three or four from the card dealt there.
    Steps,
    /// Down from Six to Ace again and again, and up from Seven beside it.
    Tomb,
    /// The same rank or suit.
    Alike,
    /// In suit from Three, Jack, Three and Seven round the corner, one for each suit.
    Year,
}

struct Case {
    id: &'static str,
    home: Home,
    homes: usize,
    /// Cards on the homes, columns, reserves, cells and waste at the start.
    dealt: usize,
    columns: Vec<usize>,
    reserves: Vec<usize>,
    cells: usize,
    waste: usize,
}

fn cases() -> Vec<Case> {
    let case = |id, home, dealt, columns: &[usize]| Case {
        id,
        home,
        homes: 4,
        dealt,
        columns: columns.to_vec(),
        reserves: vec![],
        cells: 0,
        waste: 1,
    };
    let without_waste = |case: Case| Case { waste: 0, ..case };
    let one_home = |case: Case| Case { homes: 1, ..case };
    let beside = |case: Case, reserves: &[usize]| Case {
        reserves: reserves.to_vec(),
        ..case
    };
    vec![
        case("strategy", Home::Suit, 4, &[0; 8]),
        case("strategy-plus", Home::Suit, 4, &[0; 6]),
        Case {
            cells: 4,
            ..case("strategerie", Home::Any, 0, &[0; 4])
        },
        beside(case("last-chance", Home::Suit, 0, &[1; 7]), &[1]),
        one_home(case("measure", Home::Round, 0, &[1; 8])),
        one_home(case("circle-nine", Home::Round, 1, &[1; 9])),
        beside(case("gnat", Home::Suit, 4, &[0; 4]), &[1; 6]),
        beside(case("housefly", Home::Suit, 4, &[0; 6]), &[1; 6]),
        beside(
            without_waste(case("gloaming", Home::Suit, 0, &[0; 5])),
            &[18, 17, 17],
        ),
        beside(
            without_waste(case("chamberlain", Home::Any, 0, &[0; 3])),
            &[13; 4],
        ),
        without_waste(case("old-fashioned", Home::Any, 4, &[1; 6])),
        without_waste(case("tam-o-shanter", Home::Any, 0, &[1; 4])),
        without_waste(case("scuffle", Home::Any, 4, &[1; 4])),
        case("shifting", Home::Any, 0, &[0; 4]),
        case("puss-in-the-corner", Home::Colour, 4, &[0; 4]),
        beside(case("phalanx", Home::Suit, 0, &[]), &[1; 15]),
        without_waste(case("vague", Home::FreeSuit, 0, &[1; 18])),
        Case {
            cells: 1,
            ..without_waste(case("aglet", Home::Any, 4, &[6; 8]))
        },
        without_waste(case("one234", Home::Steps, 4, &[6; 8])),
        without_waste(case("appreciate", Home::Steps, 4, &[6; 8])),
        Case {
            homes: 5,
            cells: 4,
            ..case("napoleons-tomb", Home::Tomb, 0, &[])
        },
        Case {
            homes: 3,
            ..case("dimensions", Home::Alike, 0, &[])
        },
        case("anno-domini", Home::Year, 0, &[1; 4]),
    ]
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn cards(game: &RuleGame, zone: ZoneId) -> Vec<Card> {
    game.zone(zone).iter().map(|state| state.card).collect()
}

fn sizes(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    let zones = game.spec().zones_of(role).into_iter();
    zones.map(|zone| game.zone(zone).len()).collect()
}

fn held(game: &RuleGame, role: ZoneRole) -> usize {
    sizes(game, role).iter().sum()
}

fn value(card: Card) -> usize {
    usize::from(card.rank.value())
}

/// `by` ranks on from `rank`, from King to Ace.
fn on(rank: usize, by: usize) -> usize {
    (rank - 1 + by) % 13 + 1
}

fn goes_home(game: &RuleGame, kind: Home, card: Card, home: ZoneId) -> bool {
    let homes = game.spec().zones_of(Foundation);
    let at = homes.iter().position(|&zone| zone == home).unwrap();
    let pile = cards(game, home);
    let rank = value(card);
    let Some(&top) = pile.last() else {
        return match kind {
            Home::Suit | Home::Any | Home::Colour => {
                let suit = game.spec().zones[home.index()].fixed_suit;
                rank == 1 && suit.is_none_or(|suit| suit == card.suit)
            }
            Home::Round | Home::Alike => true,
            Home::FreeSuit => game.spec().zones[home.index()].fixed_suit == Some(card.suit),
            Home::Steps => unreachable!("dealt"),
            Home::Tomb => rank == if at == 0 { 6 } else { 7 },
            Home::Year => {
                let taken = |&other: &ZoneId| {
                    cards(game, other).first().map(|first| first.suit) == Some(card.suit)
                };
                rank == [3, 11, 3, 7][at] && !homes.iter().any(taken)
            }
        };
    };
    let (last, next) = (value(top), rank);
    match kind {
        Home::Suit => next == last + 1 && card.suit == top.suit,
        Home::Any => next == last + 1,
        Home::Colour => next == last + 1 && card.suit.is_red() == top.suit.is_red(),
        Home::Round => next == on(last, 1),
        Home::FreeSuit | Home::Year => {
            pile.len() < 13 && next == on(last, 1) && card.suit == top.suit
        }
        Home::Steps => pile.len() < 13 && next == on(last, at + 1),
        Home::Tomb if at == 0 => pile.len() < 24 && next == if last == 1 { 6 } else { last - 1 },
        Home::Tomb => next == last + 1,
        Home::Alike => next == last || card.suit == top.suit,
    }
}

fn legal(game: &RuleGame, case: &Case, from: ZoneId, to: ZoneId, count: usize) -> bool {
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let pile = game.zone(from);
    let moved = &pile[pile.len() - count..];
    if !moved.iter().all(|state| state.face_up) {
        return false;
    }
    let card = moved[0].card;
    let target = cards(game, to).last().copied();
    let column = || {
        let columns = game.spec().zones_of(Tableau);
        columns.iter().position(|&zone| zone == to).unwrap()
    };
    let in_turn = |upper: Card, lower: Card| {
        upper.suit.is_red() != lower.suit.is_red() && value(lower) == on(value(upper), 1)
    };
    match (case.id, role(from), role(to)) {
        (_, Stock | Foundation, _) | (_, _, Stock | Waste) => false,
        ("strategy" | "strategy-plus", _, Foundation) => {
            count == 1
                && held(game, Stock) + held(game, Waste) == 0
                && goes_home(game, case.home, card, to)
        }
        (_, _, Foundation) => count == 1 && goes_home(game, case.home, card, to),
        ("strategerie" | "napoleons-tomb", Waste, Cell) => count == 1 && target.is_none(),
        ("aglet", Tableau, Cell) => count == 1,
        ("strategerie", Cell, Tableau) => true,
        ("last-chance", Tableau, Tableau) => count == 1 && target.is_none(),
        ("shifting", Tableau, Tableau) => {
            count == 1 && target.map_or(value(card) == 13, |under| value(card) + 1 == value(under))
        }
        ("gloaming" | "chamberlain", Reserve, Tableau) => count == 1,
        ("phalanx", Waste, Reserve) => count == 1 && target.is_none(),
        ("appreciate", Tableau, Tableau) => {
            let by = column() / 2 + 1;
            count == 1
                && target.map_or_else(
                    || {
                        let home = game.spec().zones_of(Foundation)[by - 1];
                        // Twelve steps on from the first card.
                        value(card) == on(value(cards(game, home)[0]), 12 * by)
                    },
                    |under| value(under) == on(value(card), by),
                )
        }
        ("anno-domini", Tableau, Tableau) => {
            moved
                .windows(2)
                .all(|two| in_turn(two[1].card, two[0].card))
                && target.is_none_or(|under| in_turn(card, under))
        }
        ("anno-domini", Waste, Tableau) => {
            count == 1 && target.is_none_or(|under| in_turn(card, under))
        }
        (_, Waste, Tableau) => count == 1,
        _ => false,
    }
}

fn check(game: &RuleGame, case: &Case) -> BTreeSet<(u8, u8)> {
    let mut seen = BTreeSet::new();
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let zones = (0..game.spec().zones.len() as u16).map(ZoneId);
    for from in zones.clone() {
        for to in zones.clone().filter(|&to| to != from) {
            for count in 1..=game.zone(from).len() {
                let expected = legal(game, case, from, to, count);
                let action = Action::Move {
                    from,
                    to,
                    count: count as u8,
                };
                assert_eq!(game.can_apply(action), expected, "{}: {action:?}", case.id);
                if expected {
                    seen.insert((role(from) as u8, role(to) as u8));
                }
            }
        }
    }
    seen
}

/// Every move of random play is as written, and every such game can be saved and
/// taken back to its opening.
#[test]
fn heap_games_follow_the_written_rules() {
    for case in cases() {
        let id = case.id;
        let mut seen = BTreeSet::new();
        for seed in 0..12 {
            let mut game = start(id, seed);
            assert_eq!(sizes(&game, Tableau), case.columns, "{id}");
            assert_eq!(sizes(&game, Reserve), case.reserves, "{id}");
            assert_eq!(sizes(&game, Cell), vec![0; case.cells], "{id}");
            assert_eq!(sizes(&game, Foundation).len(), case.homes, "{id}");
            assert_eq!(held(&game, Foundation), case.dealt, "{id}");
            assert_eq!(held(&game, Waste), case.waste, "{id}");
            let opening = game.clone();
            let mut save = SaveGame::new(game.deal_id());
            let mut pick = seed + 1;
            for _ in 0..300 {
                if game.outcome() != Outcome::Playing {
                    break;
                }
                seen.extend(check(&game, &case));
                let actions = game.legal_actions();
                if actions.is_empty() {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let homes = game.spec().zones_of(Foundation);
                let home = actions
                    .iter()
                    .find(|a| matches!(a, Action::Move { to, .. } if homes.contains(to)));
                let action = match home {
                    Some(&action) if pick >> 62 != 0 => action,
                    _ => actions[(pick >> 33) as usize % actions.len()],
                };
                game.apply(action).unwrap();
                save.actions.push(action);
            }
            if !game.is_won() {
                let restored = SaveGame::decode(&save.encode().unwrap()).unwrap();
                assert_eq!(restored.replay().unwrap(), game, "{id}");
            }
            while game.undo() {}
            assert_eq!(game.view(), opening.view(), "{id}");
        }
        // Every kind of move the rules name came up.
        let kinds = game_kinds(id);
        assert_eq!(seen, kinds, "{id}");
    }
}

fn game_kinds(id: &str) -> BTreeSet<(u8, u8)> {
    let game = start(id, 0);
    let rules = game.spec().rules.iter();
    rules.map(|rule| (rule.from as u8, rule.to as u8)).collect()
}

/// Play the first legal move from the waste to a column until the stock is gone.
fn lay_out(game: &mut RuleGame) {
    let waste = game.spec().first_of(Waste).unwrap();
    let columns = game.spec().zones_of(Tableau);
    for turn in 0.. {
        if game.zone(waste).is_empty() {
            break;
        }
        let left = held(game, Stock);
        let to = columns[turn % columns.len()];
        game.apply(Action::Move {
            from: waste,
            to,
            count: 1,
        })
        .unwrap();
        assert_eq!(held(game, Stock), left.saturating_sub(1));
        assert_eq!(held(game, Waste), left.min(1));
    }
}

#[test]
fn the_last_chance_turns_up_when_the_stock_is_gone() {
    let mut game = start("last-chance", 3);
    let hidden = game.spec().first_of(Reserve).unwrap();
    let columns = game.spec().zones_of(Tableau);
    let waste = game.spec().first_of(Waste).unwrap();
    while !game.zone(waste).is_empty() {
        assert!(!game.zone(hidden)[0].face_up);
        let to = columns[game.zone(waste).len() % columns.len()];
        game.apply(Action::Move {
            from: waste,
            to,
            count: 1,
        })
        .unwrap();
    }
    assert!(game.zone(hidden)[0].face_up);
    assert!(game.undo());
    assert!(!game.zone(hidden)[0].face_up);
}

#[test]
fn an_empty_heap_of_circle_nine_gets_the_open_card_first() {
    let mut filled = [0; 2];
    for seed in 0..60 {
        for (draws, filled) in filled.iter_mut().enumerate() {
            let mut game = start("circle-nine", seed);
            let [waste, home] = [Waste, Foundation].map(|role| game.spec().first_of(role).unwrap());
            let columns = game.spec().zones_of(Tableau);
            // With `draws` the open card lies on a heap and the waste is empty.
            let other = |heap: ZoneId| *columns.iter().find(|&&zone| zone != heap).unwrap();
            for &heap in &columns {
                let mut game = game.clone();
                if draws == 1 {
                    game.apply(Action::Move {
                        from: waste,
                        to: other(heap),
                        count: 1,
                    })
                    .unwrap();
                }
                let source = if draws == 1 {
                    game.spec().first_of(Stock).unwrap()
                } else {
                    waste
                };
                let next = *cards(&game, source).last().unwrap();
                let play = Action::Move {
                    from: heap,
                    to: home,
                    count: 1,
                };
                if game.apply(play).is_ok() {
                    assert_eq!(cards(&game, heap), [next]);
                    *filled += 1;
                }
            }
            assert!(game.can_apply(Action::Move {
                from: waste,
                to: columns[0],
                count: 1
            }));
            assert!(!game.can_apply(Action::Draw));
            game.apply(Action::Move {
                from: waste,
                to: columns[0],
                count: 1,
            })
            .unwrap();
            assert!(game.can_apply(Action::Draw));
        }
    }
    assert!(filled.iter().all(|&count| count > 0), "{filled:?}");
}

/// The heaps come back from right to left, each from its bottom card up.
#[test]
fn puss_in_the_corner_gathers_its_heaps_once() {
    let mut game = start("puss-in-the-corner", 5);
    let waste = game.spec().first_of(Waste).unwrap();
    assert!(!game.can_apply(Action::Redeal));
    while held(&game, Stock) > 0 {
        let to = game.spec().zones_of(Tableau)[held(&game, Stock) % 3];
        game.apply(Action::Move {
            from: waste,
            to,
            count: 1,
        })
        .unwrap();
    }
    // The last card still has to be played.
    assert!(!game.can_apply(Action::Redeal));
    lay_out(&mut game);
    let columns = game.spec().zones_of(Tableau);
    let order: Vec<_> = columns
        .iter()
        .rev()
        .flat_map(|&zone| cards(&game, zone))
        .collect();
    assert_eq!(order.len(), 48);
    game.apply(Action::Redeal).unwrap();
    for card in order {
        assert_eq!(cards(&game, waste), [card]);
        game.apply(Action::Move {
            from: waste,
            to: columns[0],
            count: 1,
        })
        .unwrap();
    }
    assert!(!game.can_apply(Action::Redeal));
}

#[test]
fn scuffle_shuffles_its_piles_twice() {
    let mut game = start("scuffle", 5);
    let all = |game: &RuleGame| -> Vec<Card> {
        let zones = [Stock, Tableau].map(|role| game.spec().zones_of(role));
        zones
            .concat()
            .iter()
            .flat_map(|&zone| cards(game, zone))
            .collect()
    };
    for _ in 0..2 {
        while held(&game, Stock) > 0 {
            assert!(!game.can_apply(Action::Redeal));
            game.apply(Action::DealRow).unwrap();
        }
        let before = all(&game);
        game.apply(Action::Redeal).unwrap();
        assert_eq!(sizes(&game, Tableau), [1; 4]);
        let after = all(&game);
        assert_ne!(before, after);
        let kinds = |cards: Vec<Card>| cards.into_iter().collect::<HashSet<_>>();
        assert_eq!(kinds(before), kinds(after));
    }
    while held(&game, Stock) > 0 {
        game.apply(Action::DealRow).unwrap();
    }
    assert!(!game.can_apply(Action::Redeal));
}

#[test]
fn stocks_deal_rows_and_passes_as_written() {
    for (id, columns, rows) in [("old-fashioned", 6, 7), ("tam-o-shanter", 4, 12)] {
        let mut game = start(id, 1);
        for row in 1..=rows {
            game.apply(Action::DealRow).unwrap();
            assert_eq!(sizes(&game, Tableau), vec![row + 1; columns]);
        }
        assert_eq!(held(&game, Stock), 0);
        assert!(!game.can_apply(Action::DealRow) && !game.can_apply(Action::Redeal));
    }
    for (id, turned) in [
        ("phalanx", 36),
        ("napoleons-tomb", 51),
        ("dimensions", 51),
        ("anno-domini", 47 + 48 + 48),
    ] {
        let mut game = start(id, 2);
        let mut count = 0;
        while game.can_apply(Action::Draw) {
            count += usize::from(held(&game, Stock) > 0);
            game.apply(Action::Draw).unwrap();
        }
        assert_eq!(count, turned, "{id}");
    }
    // A gap in Vague is filled at once.
    let mut game = start("vague", 2);
    let home = game.legal_actions()[0];
    let next = cards(&game, game.spec().first_of(Stock).unwrap()).pop();
    game.apply(home).unwrap();
    let Action::Move { from, .. } = home else {
        panic!("{home:?}")
    };
    assert_eq!(cards(&game, from).last().copied(), next);
    assert_eq!(held(&game, Stock), 33);
}

/// How many cards a home still needs before it takes this one.
fn wait(game: &RuleGame, kind: Home, card: Card) -> usize {
    let homes = game.spec().zones_of(Foundation);
    let rank = value(card);
    let steps = |by: usize, last: usize| (1..=13).find(|i| on(last, by * i) == rank).unwrap();
    homes
        .iter()
        .enumerate()
        .filter_map(|(at, &home)| {
            let pile = cards(game, home);
            let suit = game.spec().zones[home.index()].fixed_suit;
            let suit = suit.or(pile.first().map(|first| first.suit));
            let same = suit.is_none_or(|suit| suit == card.suit);
            match (kind, pile.last().map(|&top| value(top))) {
                (Home::Suit, last) if same => rank.checked_sub(last.unwrap_or(0)),
                (Home::Any | Home::Colour, last) => rank.checked_sub(last.unwrap_or(0) + 1),
                (Home::Round, Some(last)) => Some(steps(1, last)),
                (Home::FreeSuit | Home::Year, Some(last)) if same => Some(steps(1, last)),
                (Home::Steps, Some(last)) if pile.len() < 13 => {
                    let wait = steps(at + 1, last);
                    (pile.len() + wait <= 13).then_some(wait)
                }
                (Home::Tomb, last) if (at == 0) == (rank < 7) => Some(if at == 0 {
                    (last.unwrap_or(7) + 6 - rank) % 6
                } else {
                    rank.saturating_sub(last.unwrap_or(6))
                }),
                _ => None,
            }
        })
        .min()
        .unwrap_or(13)
}

/// Cards at home count most; a card that waits longer than one below it is in the way.
fn worth(game: &RuleGame, kind: Home) -> i64 {
    let mut worth = 100 * held(game, Foundation) as i64;
    for role in [Tableau, Reserve, Cell] {
        for zone in game.spec().zones_of(role) {
            let waits: Vec<_> = cards(game, zone)
                .into_iter()
                .map(|card| wait(game, kind, card))
                .collect();
            for (above, &long) in waits.iter().enumerate() {
                let first = waits[..above].iter().min();
                worth -= if first.is_some_and(|&first| first < long) {
                    30
                } else {
                    0
                };
            }
        }
    }
    worth
}

/// A player that follows the most promising lines side by side.
fn wins(id: &str, kind: Home, seed: u64, width: usize) -> Option<RuleGame> {
    let mut seen = HashSet::new();
    let mut lines = vec![start(id, seed)];
    for _ in 0..400 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                game.apply(action).unwrap();
                if game.is_won() {
                    return Some(game.clone());
                }
                let mut hash = DefaultHasher::new();
                game.redeals_used().hash(&mut hash);
                for zone in 0..game.spec().zones.len() {
                    (zone, cards(game, ZoneId(zone as u16))).hash(&mut hash);
                }
                if seen.insert(hash.finish()) {
                    next.push((worth(game, kind), line, action));
                }
                game.undo();
            }
        }
        next.sort_by_key(|&(worth, ..)| std::cmp::Reverse(worth));
        next.truncate(width);
        lines = next
            .into_iter()
            .map(|(_, line, action)| {
                let mut game = lines[line].clone();
                game.apply(action).unwrap();
                game
            })
            .collect();
    }
    None
}

/// Deals that the player above wins.
#[test]
fn every_heap_game_can_be_won() {
    let cases = cases();
    for (id, seed, width) in [
        ("strategy", 0, 3),
        ("strategy-plus", 22, 30),
        ("strategerie", 0, 3),
        ("last-chance", 75, 30),
        ("measure", 2, 3),
        ("circle-nine", 12, 3),
        ("housefly", 9, 3),
        ("gloaming", 90, 30),
        ("chamberlain", 29, 3),
        ("old-fashioned", 81, 3),
        ("tam-o-shanter", 2545, 4),
        ("scuffle", 1, 3),
        ("shifting", 0, 3),
        ("puss-in-the-corner", 4, 3),
        ("phalanx", 65, 30),
        ("vague", 72, 3),
        ("aglet", 14, 3),
        ("one234", 57, 200),
        ("appreciate", 2, 3),
        ("napoleons-tomb", 0, 30),
        ("dimensions", 3, 3),
        ("anno-domini", 19, 3),
    ] {
        let case = cases.iter().find(|case| case.id == id).unwrap();
        assert!(wins(id, case.home, seed, width).is_some(), "{id}");
    }
}
