//! Games whose foundations open, or serve the piles, in an order of their own,
//! against their rules written again.

mod shared;

use shared::table::{count, legal, piles, single_moves, stock, walk, Face};
use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use ZoneRole::{Foundation, Stock, Tableau, Waste};

/// The suit of a foundation, if it has one, and its ranks in order.
fn home(id: &str, at: usize) -> (Option<usize>, Vec<u8>) {
    let round = |first: u8, up: bool| -> Vec<u8> {
        let step = if up { 0 } else { 11 };
        let next = |rank: &u8| Some((rank + step) % 13 + 1);
        std::iter::successors(Some(first), next).take(13).collect()
    };
    let second = at >= 4;
    match id {
        "st-helena" => (Some(at % 4), round(if second { 1 } else { 13 }, second)),
        "les-quatre-coins" | "sly-fox" => {
            (Some(at % 4), round(if second { 13 } else { 1 }, !second))
        }
        "regal-family" => match at {
            6 => (Some(1), round(1, true)),
            7 => (Some(1), round(11, false)),
            _ => (Some([0, 2, 3][at % 3]), round(10, false)),
        },
        "precedence" => (None, round(13 - at as u8, false)),
        // The couple of diamonds comes first.
        "matrimony" => {
            let (suit, up) = [(1, false), (1, true)].get(at).copied().unwrap_or_else(|| {
                let at = at - 2;
                ([0, 2, 3][at % 3], at >= 3)
            });
            (Some(suit), round(if up { 12 } else { 11 }, up))
        }
        _ => unreachable!(),
    }
}

fn goes_home(id: &str, homes: &[Vec<Face>], at: usize, card: Face) -> bool {
    let (suit, ranks) = home(id, at);
    let opened = id != "precedence" || at == 0 || !homes[at - 1].is_empty();
    opened && suit.is_none_or(|suit| suit == card.1) && ranks.get(homes[at].len()) == Some(&card.0)
}

const GAMES: [&str; 6] = [
    "st-helena",
    "les-quatre-coins",
    "regal-family",
    "precedence",
    "sly-fox",
    "matrimony",
];

#[test]
fn tables_are_dealt_as_written() {
    let dealt = [
        [8, 96, 0],
        [0, 12, 92],
        [0, 20, 84],
        [1, 0, 103],
        [8, 20, 76],
        [2, 16, 86],
    ];
    for (id, expected) in GAMES.into_iter().zip(dealt) {
        let game = start(id, 3);
        let found = [Foundation, Tableau, Stock].map(|role| count(&game, role));
        assert_eq!(found, expected, "{id}");
        for (at, pile) in piles(&game, Foundation).iter().enumerate() {
            let (suit, ranks) = home(id, at);
            let right = |card: &Face| card.0 == ranks[0] && suit.is_none_or(|suit| suit == card.1);
            assert!(pile.iter().all(right), "{id}");
        }
    }
}

#[test]
fn moves_follow_the_rules() {
    for id in GAMES {
        let (mut home_moves, mut builds) = (0, 0);
        let closed = std::cell::Cell::new(0);
        for seed in 1..=12 {
            // Drawn cards on the piles of Sly Fox.
            let mut placed: Option<usize> = None;
            walk(id, seed, 400, |before, action, _| {
                let homes = piles(before, Foundation);
                let empty_stock = count(before, Stock) == 0;
                let first_round = before.redeals_used() == 0;
                let locked = placed.is_some_and(|placed| placed % 20 > 0)
                    && !(empty_stock && count(before, Waste) == 0);
                let from = [("waste", Waste), ("column", Tableau)];
                let to = [("home", Foundation), ("column", Tableau)];
                let expected =
                    single_moves(before, &from, &to, |(from, a), card, (to, b), pile| {
                        if to == "home" {
                            let far = match id {
                                // Four piles above, two at the side, four below, two more.
                                "st-helena" => {
                                    first_round
                                        && (b < 4 && (6..10).contains(&a) || b >= 4 && a < 4)
                                }
                                "les-quatre-coins" => {
                                    let corner = [0, 5, 6, 11].contains(&a);
                                    let beside = if a < 6 { a.wrapping_sub(1) } else { a - 3 };
                                    !empty_stock && !pile.is_empty() && !corner && beside != b
                                }
                                _ => locked && from == "column",
                            };
                            let fits = goes_home(id, &homes, b, card);
                            closed.set(closed.get() + usize::from(fits && far));
                            return fits && !far;
                        }
                        let near = pile.last().is_some_and(|top| top.0.abs_diff(card.0) == 1);
                        match id {
                            "st-helena" => near,
                            "les-quatre-coins" => near && empty_stock,
                            "regal-family" => {
                                near && empty_stock && pile.last().unwrap().1 == card.1
                            }
                            "sly-fox" => from == "waste",
                            _ => false,
                        }
                    });
                assert_eq!(legal(before), expected, "{id} {seed}");
                home_moves += expected.iter().filter(|(.., to)| to.0 == "home").count();
                builds += expected.iter().filter(|(.., to)| to.0 == "column").count();
                if let Action::Move { from, to, .. } = action {
                    let role =
                        |zone: solgame_core::engine::ZoneId| before.spec().zones[zone.index()].role;
                    if (role(from), role(to)) == (Waste, Tableau) {
                        placed = Some(placed.unwrap_or(0) + 1);
                    }
                }
            });
        }
        assert!(home_moves > 20, "{id}");
        assert_eq!(
            builds == 0,
            ["precedence", "matrimony"].contains(&id),
            "{id}"
        );
        let closes = ["st-helena", "les-quatre-coins", "sly-fox"].contains(&id);
        assert_eq!(closed.get() > 0, closes, "{id}");
    }
}

#[test]
fn sly_fox_fills_gaps_until_a_card_is_placed() {
    let gaps = |game: &RuleGame| {
        let columns = piles(game, Tableau).into_iter();
        columns.filter(Vec::is_empty).count()
    };
    let (mut filled, mut left) = (0, 0);
    for seed in 1..=10 {
        let mut game = start("sly-fox", seed);
        let homes = game.spec().zones_of(Foundation);
        let columns = game.spec().zones_of(Tableau);
        // Cards go home when they can, or else to the first pile.
        let mut placed = 0;
        loop {
            let actions = game.legal_actions();
            let home =
                |action: &&Action| matches!(action, Action::Move { to, .. } if homes.contains(to));
            let Some(&action) = actions.iter().find(home).or(actions.first()) else {
                break;
            };
            let before = gaps(&game);
            let supply = count(&game, Stock) + count(&game, Waste);
            game.apply(action).unwrap();
            if matches!(action, Action::Move { to, .. } if columns.contains(&to)) {
                placed += 1;
            } else if action != Action::Draw && supply > 0 {
                filled +=
                    usize::from(placed == 0 && count(&game, Stock) + count(&game, Waste) < supply);
                assert!(placed > 0 || gaps(&game) == 0);
            }
            left += usize::from(gaps(&game) > before);
        }
        assert_eq!(count(&game, Stock) + count(&game, Waste), 0);
    }
    assert!(filled > 5 && left > 5, "{filled} {left}");
}

/// The cards in the order in which a redeal gives them out.
fn stream(id: &str, game: &RuleGame) -> Vec<Face> {
    let columns = piles(game, Tableau).into_iter().rev();
    match id {
        "st-helena" => columns.flat_map(|pile| pile.into_iter().rev()).collect(),
        _ => columns.flatten().collect(),
    }
}

#[test]
fn redeals_keep_the_order() {
    for (id, most) in [("st-helena", 2), ("les-quatre-coins", 2)] {
        let mut met = 0;
        for seed in 1..=10 {
            walk(id, seed, 600, |before, action, after| {
                assert_eq!(
                    before.can_apply(Action::Redeal),
                    count(before, Stock) == 0 && before.redeals_used() < most && !before.is_won()
                );
                if action != Action::Redeal {
                    return;
                }
                met += 1;
                let cards = stream(id, before);
                let columns = piles(after, Tableau);
                let rows = if id == "st-helena" { 8 } else { 1 };
                for (at, card) in cards.iter().enumerate().take(12 * rows) {
                    assert_eq!(columns[at % 12][at / 12], *card, "{id} {seed}");
                }
                let rest = cards.get(12 * rows..).unwrap_or_default();
                assert_eq!(stock(after), rest);
            });
        }
        assert!(met > 10, "{id}");
    }
}

#[test]
fn matrimony_deals_out_each_pile_once() {
    let mut game = start("matrimony", 4);
    while game.can_apply(Action::DealRow) {
        game.apply(Action::DealRow).unwrap();
    }
    for turn in 0..16 {
        let mut expected = piles(&game, Tableau);
        let own = 15 - turn;
        let cards = std::mem::take(&mut expected[own]);
        for (step, card) in cards.into_iter().enumerate() {
            expected[(own + step) % 16].push(card);
        }
        game.apply(Action::Redeal).unwrap();
        assert_eq!(piles(&game, Tableau), expected, "{turn}");
    }
    assert!(!game.can_apply(Action::Redeal));
}

/// A game, a deal of it that a search wins, and the width of the search.
const WINS: [(&str, u64, usize); 5] = [
    ("st-helena", 1, 30),
    ("les-quatre-coins", 1, 30),
    ("regal-family", 2, 60),
    ("precedence", 18, 6),
    ("sly-fox", 1, 30),
];

/// Play every card that fits, and deal when none does.
fn luck_wins(id: &str, seed: u64) -> bool {
    let mut game = start(id, seed);
    loop {
        let actions = game.legal_actions();
        let play = |action: &&Action| matches!(action, Action::Move { .. });
        let Some(&action) = actions.iter().find(play).or(actions.first()) else {
            return game.is_won();
        };
        game.apply(action).unwrap();
    }
}

#[test]
fn games_can_be_won() {
    assert!(luck_wins("matrimony", 139));
    for (id, seed, width) in WINS {
        let won = first_win(start(id, seed), 1500, width, |game| worth(id, game));
        assert!(won.is_some(), "no win in {id}");
    }
}

/// How promising a board is: cards that lie above one that is wanted before them
/// stand in the way.
fn worth(id: &str, game: &RuleGame) -> i64 {
    let homes = piles(game, Foundation);
    if id == "precedence" {
        // Foundations that are equally long wait for the most different ranks.
        let even = homes
            .iter()
            .map(|home| (home.len() * (27 - home.len())) as i64);
        return even.sum::<i64>() - 60 * i64::from(game.redeals_used());
    }
    let wait = |card: Face| {
        let waits = homes.iter().enumerate().filter_map(|(at, home_cards)| {
            let (suit, ranks) = home(id, at);
            let place = ranks.iter().position(|&rank| rank == card.0)?;
            let fits = suit.is_none_or(|suit| suit == card.1);
            (fits && place >= home_cards.len()).then(|| (place - home_cards.len()) as i64)
        });
        waits.min().unwrap_or(13)
    };
    let mut blocked = 0;
    for pile in piles(game, Tableau) {
        let mut soonest = 13;
        for card in pile {
            let wait = wait(card);
            blocked += (wait - soonest).max(0) + i64::from(wait > soonest) * 3;
            soonest = soonest.min(wait);
        }
    }
    let home = homes.concat().len() as i64;
    12 * home - blocked - 15 * i64::from(game.redeals_used().min(3))
}
