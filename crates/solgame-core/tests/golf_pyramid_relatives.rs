//! Openings and rules of the Golf and Pyramid relatives added in #877, checked
//! against rules written out here rather than against the specs.
use solgame_core::engine::{
    registry, save::SaveGame, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn zones(game: &RuleGame, role: ZoneRole) -> Vec<ZoneId> {
    game.spec().zones_of(role)
}

fn sizes(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    zones(game, role)
        .iter()
        .map(|&zone| game.zone(zone).len())
        .collect()
}

fn top(game: &RuleGame, zone: ZoneId) -> Option<Card> {
    game.zone(zone).last().map(|card| card.card)
}

/// Plays at random and hands every position to `check`; then the save must
/// replay to the same position and undo must lead back to the deal.
fn play(id: &str, seed: u64, mut check: impl FnMut(&RuleGame)) {
    let mut game = start(id, seed);
    let opening = game.clone();
    let mut save = SaveGame::new(game.deal_id());
    let mut pick = seed + 1;
    for _ in 0..400 {
        check(&game);
        let actions = game.legal_actions();
        if actions.is_empty() || game.outcome() != Outcome::Playing {
            break;
        }
        pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        // Prefer cards that leave the table, so that deals get somewhere.
        let leaving: Vec<_> = actions
            .iter()
            .copied()
            .filter(|action| !matches!(action, Action::Draw | Action::DealRow))
            .collect();
        let from = if leaving.is_empty() || pick >> 61 == 0 {
            &actions
        } else {
            &leaving
        };
        let action = from[(pick >> 33) as usize % from.len()];
        game.apply(action).unwrap();
        save.actions.push(action);
    }
    // A won deal has nothing to go on with, so its save is refused.
    if game.outcome() != Outcome::Won {
        let restored = SaveGame::decode(&save.encode().unwrap()).unwrap();
        assert_eq!(restored.replay().unwrap(), game, "{id}");
    }
    while game.undo() {}
    assert_eq!(game.view(), opening.view(), "{id}");
}

struct Golf {
    id: &'static str,
    /// Columns or fans, their height, targets, cards on each target, stock.
    deal: (usize, usize, usize, usize, usize),
    wraps: bool,
    /// Whether the cards in the stock have to be played too.
    everything: bool,
}

const GOLF: [Golf; 7] = [
    golf("all-in-a-row", (13, 4, 1, 0, 0), true, true),
    golf("putt-putt", (7, 5, 1, 1, 16), true, false),
    golf("panther-creek", (12, 12, 1, 1, 63), false, false),
    golf("lincoln-greens", (12, 12, 1, 1, 63), true, false),
    golf("binary-star", (17, 6, 2, 1, 0), true, true),
    golf("eliminator", (4, 13, 6, 0, 0), true, true),
    golf("ants", (4, 1, 4, 1, 44), true, true),
];

const fn golf(
    id: &'static str,
    deal: (usize, usize, usize, usize, usize),
    wraps: bool,
    everything: bool,
) -> Golf {
    Golf {
        id,
        deal,
        wraps,
        everything,
    }
}

fn targets(game: &RuleGame) -> Vec<ZoneId> {
    let homes = zones(game, ZoneRole::Foundation);
    if homes.is_empty() {
        zones(game, ZoneRole::Waste)
    } else {
        homes
    }
}

fn next_to(card: Card, onto: Option<Card>, wraps: bool) -> bool {
    onto.is_none_or(|onto| {
        let apart = card.rank.value().abs_diff(onto.rank.value());
        apart == 1 || wraps && apart == 12
    })
}

#[test]
fn golf_games_follow_the_written_rules() {
    for case in GOLF {
        let id = case.id;
        let (columns, height, homes, dealt, stock) = case.deal;
        let (mut played, mut wrapped, mut won) = (0, 0, 0);
        // Random play seldom wins Eliminator.
        for seed in 0..if id == "eliminator" { 40 } else { 12 } {
            let game = start(id, seed);
            assert_eq!(sizes(&game, ZoneRole::Tableau), vec![height; columns]);
            assert_eq!(sizes(&game, ZoneRole::Stock).iter().sum::<usize>(), stock);
            let piles = targets(&game);
            assert_eq!(piles.len(), homes, "{id}");
            assert!(piles.iter().all(|&zone| game.zone(zone).len() == dealt));
            for zone in zones(&game, ZoneRole::Tableau) {
                assert!(game.zone(zone).iter().all(|card| card.face_up), "{id}");
            }
            play(id, seed, |game| {
                let left: usize = sizes(game, ZoneRole::Tableau).iter().sum::<usize>()
                    + usize::from(case.everything)
                        * sizes(game, ZoneRole::Stock).iter().sum::<usize>();
                assert_eq!(game.outcome() == Outcome::Won, left == 0, "{id}");
                won += usize::from(left == 0);
                let piles = targets(game);
                for from in (0..game.spec().zones.len()).map(|i| ZoneId(i as u16)) {
                    for to in (0..game.spec().zones.len()).map(|i| ZoneId(i as u16)) {
                        let column = game.spec().zones[from.index()].role == ZoneRole::Tableau;
                        let expected = column
                            && left > 0
                            && piles.contains(&to)
                            && top(game, from)
                                .is_some_and(|card| next_to(card, top(game, to), case.wraps));
                        let action = Action::Move { from, to, count: 1 };
                        assert_eq!(game.can_apply(action), expected, "{id}: {action:?}");
                        played += usize::from(expected);
                        wrapped += usize::from(
                            expected && !next_to(top(game, from).unwrap(), top(game, to), false),
                        );
                    }
                }
                if stock > 0 && left > 0 {
                    let action = if id == "ants" {
                        Action::DealRow
                    } else {
                        Action::Draw
                    };
                    let more = sizes(game, ZoneRole::Stock)[0] > 0;
                    assert_eq!(game.can_apply(action), more, "{id}");
                    let mut after = game.clone();
                    if more {
                        after.apply(action).unwrap();
                        let on = if id == "ants" {
                            zones(game, ZoneRole::Tableau)
                        } else {
                            piles
                        };
                        for zone in on {
                            assert_eq!(after.zone(zone).len(), game.zone(zone).len() + 1);
                        }
                    }
                }
            });
        }
        assert!(played > 0, "{id}");
        assert_eq!(wrapped > 0, case.wraps, "{id}");
        let easy = matches!(id, "putt-putt" | "lincoln-greens" | "eliminator");
        assert!(won > 0 || !easy, "{id} is never won");
    }
}

#[test]
fn binary_star_starts_from_its_two_stars() {
    for seed in 0..20 {
        let game = start("binary-star", seed);
        let stars: Vec<_> = targets(&game)
            .into_iter()
            .map(|zone| top(&game, zone).unwrap())
            .collect();
        let star = |rank, suit| Card { rank, suit };
        assert_eq!(
            stars,
            [
                star(Rank::Ace, Suit::Spades),
                star(Rank::King, Suit::Hearts)
            ]
        );
    }
}

/// Which pyramid card, by row and place, lies on which: the rows of each pyramid
/// from its tip, or from its full row when it stands on the tip.
fn covers(rows: &[(usize, bool)]) -> Vec<Vec<usize>> {
    let mut all: Vec<Vec<usize>> = Vec::new();
    for &(rows, tip_down) in rows {
        let first = all.len();
        let place = |row: usize, col: usize| {
            first
                + if tip_down {
                    (0..row).map(|row| rows - row).sum::<usize>()
                } else {
                    (0..row).map(|row| row + 1).sum::<usize>()
                }
                + col
        };
        for row in 0..rows {
            let across = if tip_down { rows - row } else { row + 1 };
            for col in 0..across {
                let mut on = Vec::new();
                if row + 1 < rows && tip_down {
                    if col > 0 {
                        on.push(place(row + 1, col - 1));
                    }
                    if col + 1 < across {
                        on.push(place(row + 1, col));
                    }
                } else if row + 1 < rows {
                    on.extend([place(row + 1, col), place(row + 1, col + 1)]);
                }
                all.push(on);
            }
        }
    }
    all
}

struct Pairs {
    id: &'static str,
    pyramids: &'static [(usize, bool)],
    stock: usize,
    wastes: usize,
    /// How often the waste may be turned over; `None` for no limit.
    redeals: Option<u32>,
    draw: usize,
    open_stock: bool,
    fits: fn(u8, u8) -> bool,
    everything: bool,
}

const THIRTEEN: fn(u8, u8) -> bool = |a, b| a + b == 13;

fn pair_cases() -> Vec<Pairs> {
    let pyramid = Pairs {
        id: "",
        pyramids: &[(7, false)],
        stock: 24,
        wastes: 1,
        redeals: Some(0),
        draw: 1,
        open_stock: true,
        fits: THIRTEEN,
        everything: true,
    };
    vec![
        Pairs {
            id: "double-pyramid",
            pyramids: &[(9, false)],
            stock: 59,
            redeals: Some(2),
            ..pyramid
        },
        Pairs {
            id: "king-tut",
            redeals: None,
            draw: 3,
            open_stock: false,
            everything: false,
            ..pyramid
        },
        Pairs {
            id: "cheops",
            fits: |a, b| a.abs_diff(b) <= 1,
            ..pyramid
        },
        Pairs {
            id: "dark-pyramid",
            redeals: Some(2),
            ..pyramid
        },
        Pairs {
            id: "pharaohs",
            pyramids: &[(7, false), (6, false), (2, false)],
            stock: 0,
            wastes: 0,
            open_stock: false,
            ..pyramid
        },
        Pairs {
            id: "pyramid-dozen",
            stock: 0,
            wastes: 0,
            open_stock: false,
            fits: |a, b| a + b == 12 || a.min(b) == 12 && a.max(b) == 13,
            ..pyramid
        },
        Pairs {
            id: "triangle",
            pyramids: &[(7, true)],
            wastes: 2,
            open_stock: false,
            ..pyramid
        },
        Pairs {
            id: "eleven-triangle",
            pyramids: &[(7, true)],
            wastes: 2,
            open_stock: false,
            fits: |a, b| a + b == 11 || a == b && a > 10,
            ..pyramid
        },
    ]
}

#[test]
fn pairing_games_follow_the_written_rules() {
    for case in pair_cases() {
        let id = case.id;
        let covers = covers(case.pyramids);
        let kings = (case.fits)(6, 7) && !(case.fits)(7, 7);
        let (mut pairs, mut stock_pairs, mut turned) = (0, 0, 0);
        for seed in 0..8 {
            let game = start(id, seed);
            let cells = zones(&game, ZoneRole::Pyramid);
            assert_eq!(cells.len(), covers.len(), "{id}");
            assert_eq!(
                sizes(&game, ZoneRole::Stock).iter().sum::<usize>(),
                case.stock
            );
            assert_eq!(sizes(&game, ZoneRole::Waste), vec![0; case.wastes], "{id}");
            let sides = if id == "pyramid-dozen" {
                vec![4; 6]
            } else {
                vec![]
            };
            assert_eq!(sizes(&game, ZoneRole::Tableau), sides, "{id}");
            let mut redeals = 0;
            let mut last_stock = case.stock;
            play(id, seed, |game| {
                let removed = sizes(game, ZoneRole::Discard)[0];
                let total = 52 * usize::from(game.spec().decks);
                let pyramid: usize = sizes(game, ZoneRole::Pyramid).iter().sum();
                let done = if case.everything {
                    removed == total
                } else {
                    pyramid == 0
                };
                assert_eq!(game.outcome() == Outcome::Won, done, "{id}");
                if done {
                    return;
                }
                let free = |zone: ZoneId| {
                    let open = match cells.iter().position(|&cell| cell == zone) {
                        Some(cell) => covers[cell]
                            .iter()
                            .all(|&on| game.zone(cells[on]).is_empty()),
                        None => match game.spec().zones[zone.index()].role {
                            ZoneRole::Waste | ZoneRole::Tableau => true,
                            ZoneRole::Stock => case.open_stock,
                            _ => false,
                        },
                    };
                    top(game, zone)
                        .filter(|_| open)
                        .map(|card| card.rank.value())
                };
                for (cell, on) in cells.iter().zip(&covers) {
                    let clear = on.iter().all(|&on| game.zone(cells[on]).is_empty());
                    for card in game.zone(*cell) {
                        assert_eq!(card.face_up, clear || id != "dark-pyramid", "{id}");
                    }
                }
                let all = game.spec().zones.len();
                for a in 0..all {
                    let (first, one) = (ZoneId(a as u16), free(ZoneId(a as u16)));
                    let single = kings && one == Some(13);
                    assert_eq!(game.can_apply(Action::Remove(first)), single, "{id} {a}");
                    for b in a + 1..all {
                        let second = ZoneId(b as u16);
                        let expected = one
                            .zip(free(second))
                            .is_some_and(|(one, two)| (case.fits)(one, two));
                        let action = Action::Pair(first, second);
                        assert_eq!(game.can_apply(action), expected, "{id}: {action:?}");
                        pairs += usize::from(expected);
                        let stock = game.spec().zones[a].role == ZoneRole::Stock;
                        stock_pairs += usize::from(expected && stock);
                    }
                }
                if case.stock == 0 {
                    return;
                }
                let stock = sizes(game, ZoneRole::Stock)[0];
                let waste: usize = sizes(game, ZoneRole::Waste).iter().sum();
                redeals += u32::from(stock > last_stock);
                last_stock = stock;
                for card in game.zone(zones(game, ZoneRole::Stock)[0]) {
                    assert_eq!(card.face_up, case.open_stock, "{id}");
                }
                let action = if case.wastes == 2 {
                    Action::DealRow
                } else {
                    Action::Draw
                };
                let again =
                    stock == 0 && waste > 0 && case.redeals.is_none_or(|most| redeals < most);
                assert_eq!(game.can_apply(action), stock > 0 || again, "{id}");
                turned += usize::from(again);
                if stock > 0 {
                    let mut after = game.clone();
                    after.apply(action).unwrap();
                    let now: usize = sizes(&after, ZoneRole::Waste).iter().sum();
                    assert_eq!(now - waste, stock.min(case.draw.max(case.wastes)), "{id}");
                }
            });
        }
        assert!(pairs > 0, "{id}");
        assert_eq!(stock_pairs > 0, case.open_stock, "{id}");
        assert_eq!(turned > 0, case.redeals != Some(0), "{id}");
    }
}

#[test]
fn escalator_plays_uncovered_pyramid_cards_on_the_waste() {
    let covers = covers(&[(7, false)]);
    let mut won = 0;
    for seed in 0..30 {
        let game = start("escalator", seed);
        assert_eq!(sizes(&game, ZoneRole::Pyramid), vec![1; 28]);
        assert_eq!(sizes(&game, ZoneRole::Stock), [23]);
        assert_eq!(sizes(&game, ZoneRole::Waste), [1]);
        play("escalator", seed, |game| {
            let cells = zones(game, ZoneRole::Pyramid);
            let waste = zones(game, ZoneRole::Waste)[0];
            let left: usize = sizes(game, ZoneRole::Pyramid).iter().sum();
            assert_eq!(game.outcome() == Outcome::Won, left == 0);
            won += usize::from(left == 0);
            for (&from, on) in cells.iter().zip(&covers) {
                let clear = on.iter().all(|&on| game.zone(cells[on]).is_empty());
                let expected = clear
                    && top(game, from).is_some_and(|card| next_to(card, top(game, waste), true));
                let action = Action::Move {
                    from,
                    to: waste,
                    count: 1,
                };
                assert_eq!(game.can_apply(action), expected, "{action:?}");
            }
        });
    }
    assert!(won > 0);
}
