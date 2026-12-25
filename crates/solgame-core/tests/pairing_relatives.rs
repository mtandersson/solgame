//! Openings and rules of the games that remove cards in pairs or groups, and of
//! Beehive, checked against rules written out here rather than
//! against the specs.
mod shared;

use shared::{first_win, start};
use std::collections::BTreeSet;

use solgame_core::engine::{
    registry, save::SaveGame, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};

use ZoneRole::{Discard, Foundation, Pyramid, Reserve, Stock, Tableau, Waste};

fn sizes(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&zone| game.zone(zone).len()).collect()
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

struct Case {
    id: &'static str,
    /// Cards in each column, then the reserve piles and the stock.
    columns: Vec<usize>,
    reserve: &'static [usize],
    stock: usize,
    /// Only the last card of each column is open.
    hidden: bool,
    /// Whether these cards leave together, or the one card alone.
    leaves: fn(&[Card]) -> bool,
    /// The most cards that ever leave together.
    most: usize,
    /// Whether two places of the grid lie so that their cards may leave together.
    near: fn(usize, usize) -> bool,
    /// Where the stock replaces every card that leaves.
    refilled: Option<ZoneRole>,
    /// Cards left when the game is won.
    left: usize,
}

fn values(cards: &[Card]) -> Vec<u8> {
    let mut values: Vec<_> = cards.iter().map(|card| card.rank.value()).collect();
    values.sort_unstable();
    values
}

fn cases() -> Vec<Case> {
    let slots = |id, count, leaves, left| Case {
        id,
        columns: vec![1; count],
        reserve: &[],
        hidden: false,
        stock: 52 - count,
        leaves,
        most: 2,
        near: |_, _| true,
        refilled: Some(Tableau),
        left,
    };
    let open = |id, columns, leaves| Case {
        id,
        columns,
        reserve: &[],
        hidden: false,
        stock: 0,
        leaves,
        most: 2,
        near: |_, _| true,
        refilled: None,
        left: 0,
    };
    let fourteen: fn(&[Card]) -> bool = |cards| matches!(values(cards)[..], [a, b] if a + b == 14);
    let alike: fn(&[Card]) -> bool = |cards| matches!(values(cards)[..], [a, b] if a == b);
    let thirteen: fn(&[Card]) -> bool = |cards| match values(cards)[..] {
        [13] => true,
        [a, b] => a + b == 13,
        _ => false,
    };
    vec![
        open("fourteen-out", [vec![5; 4], vec![4; 8]].concat(), fourteen),
        open("patient-pairs", vec![4; 13], alike),
        Case {
            reserve: &[1; 4],
            ..open("nestor", vec![6; 8], alike)
        },
        Case {
            reserve: &[1; 9],
            ..open("vertical", vec![6, 6, 6, 7, 6, 6, 6], alike)
        },
        Case {
            stock: 19,
            ..open("links", vec![4, 5, 5, 5, 5, 5, 4], thirteen)
        },
        Case {
            reserve: &[0; 2],
            refilled: None,
            ..slots("five-piles", 5, thirteen, 0)
        },
        Case {
            columns: vec![4; 12],
            hidden: true,
            stock: 4,
            ..slots("doublets", 12, alike, 0)
        },
        slots("thirteens", 10, thirteen, 0),
        Case {
            most: 4,
            ..slots(
                "tens",
                13,
                |cards| match values(cards)[..] {
                    [a, b] => a + b == 10,
                    [a, b, c, d] => a >= 10 && a == b && b == c && c == d,
                    _ => false,
                },
                0,
            )
        },
        slots("simple-pairs", 9, alike, 0),
        slots("simple-carlo", 25, alike, 0),
        Case {
            near: touching,
            refilled: None,
            ..slots("monte-carlo", 25, alike, 0)
        },
        Case {
            near: touching,
            ..slots("neighbour", 25, thirteen, 0)
        },
        Case {
            near: |a, b| a % 4 == b % 4 || a / 4 == b / 4,
            ..slots(
                "aces-square",
                16,
                |cards| matches!(cards, [a, b] if a.suit == b.suit && !values(cards).contains(&1)),
                4,
            )
        },
        Case {
            most: 9,
            ..slots(
                "fifteens",
                16,
                |cards| match values(cards)[..] {
                    [a, b, c, d] if a >= 10 => a == b && b == c && c == d,
                    [_, .., last] => last < 10 && values(cards).iter().sum::<u8>() == 15,
                    _ => false,
                },
                0,
            )
        },
        open("giza", vec![3; 8], thirteen),
        Case {
            most: 3,
            ..slots(
                "elevens",
                9,
                |cards| match values(cards)[..] {
                    [11, 12, 13] => true,
                    [a, b] => a + b == 11,
                    _ => false,
                },
                0,
            )
        },
        open("tens-out", [vec![5; 4], vec![4; 8]].concat(), |cards| {
            matches!(
                values(cards)[..],
                [1, 9]
                    | [2, 8]
                    | [3, 7]
                    | [4, 6]
                    | [5, 5]
                    | [10, 10]
                    | [11, 11]
                    | [12, 12]
                    | [13, 13]
            )
        }),
        open(
            "double-fourteens",
            [vec![6; 14], vec![5; 4]].concat(),
            fourteen,
        ),
        open("juvenile", [vec![8], vec![6; 16]].concat(), fourteen),
        Case {
            reserve: &[2],
            ..open("gay-gordons", vec![5; 10], |cards| {
                matches!(
                    values(cards)[..],
                    [1, 10] | [2, 9] | [3, 8] | [4, 7] | [5, 6] | [11, 11] | [12, 13]
                )
            })
        },
        Case {
            most: 4,
            ..slots(
                "eighteens",
                12,
                |cards| match values(cards)[..] {
                    [1] => true,
                    [a, b, c, court] => a < b && b < c && c <= 10 && court > 10 && a + b + c == 18,
                    _ => false,
                },
                0,
            )
        },
        Case {
            most: 4,
            ..slots(
                "nines",
                9,
                |cards| match values(cards)[..] {
                    [9] | [10, 11, 12, 13] => true,
                    [a, b] => a + b == 9,
                    _ => false,
                },
                0,
            )
        },
        Case {
            most: 3,
            ..slots(
                "suit-elevens",
                15,
                |cards| {
                    let one_suit = cards.iter().all(|card| card.suit == cards[0].suit);
                    one_suit
                        && match values(cards)[..] {
                            [11, 12, 13] => true,
                            [a, b] => a + b == 11,
                            _ => false,
                        }
                },
                0,
            )
        },
        slots(
            "block-ten",
            9,
            |cards| {
                matches!(
                    values(cards)[..],
                    [1, 9] | [2, 8] | [3, 7] | [4, 6] | [5, 5] | [11, 11] | [12, 12] | [13, 13]
                )
            },
            4,
        ),
        slots(
            "neptune",
            8,
            |cards| matches!(values(cards)[..], [a, b] if a + 1 == b),
            4,
        ),
        slots(
            "shuffle",
            8,
            |cards| matches!(values(cards)[..], [a, b] if a + 1 == b || (a, b) == (1, 13)),
            0,
        ),
        slots(
            "criss-cross",
            4,
            |cards| matches!(values(cards)[..], [a, b] if a == b),
            0,
        ),
        Case {
            refilled: None,
            ..slots(
                "suits-up",
                4,
                |cards| cards.len() == 2 && cards[0].suit == cards[1].suit,
                4,
            )
        },
        Case {
            columns: vec![3; 10],
            reserve: &[1, 1, 1],
            stock: 19,
            refilled: Some(Reserve),
            ..slots("friday", 10, thirteen, 0)
        },
    ]
}

/// Whether these places of a five by five grid touch, also at a corner.
fn touching(a: usize, b: usize) -> bool {
    a != b && (a % 5).abs_diff(b % 5) <= 1 && (a / 5).abs_diff(b / 5) <= 1
}

/// Whether both cards that lie on this one of a pyramid are gone.
fn uncovered(game: &RuleGame, zone: ZoneId) -> bool {
    let places = game.spec().zones_of(Pyramid);
    let at = places.iter().position(|&place| place == zone).unwrap();
    let row = (0..7).rfind(|row| row * (row + 1) / 2 <= at).unwrap();
    let on_it = [at + row + 1, at + row + 2];
    let gone = |&at: &usize| {
        places
            .get(at)
            .is_none_or(|&zone| game.zone(zone).is_empty())
    };
    on_it.iter().all(gone)
}

/// Every set of open top cards that may leave, by the rules above.
fn expected(game: &RuleGame, case: &Case) -> BTreeSet<Vec<ZoneId>> {
    fn grow(
        case: &Case,
        tops: &[(ZoneId, Card)],
        zones: &mut Vec<ZoneId>,
        cards: &mut Vec<Card>,
        out: &mut BTreeSet<Vec<ZoneId>>,
    ) {
        let near = match zones[..] {
            [a, b] => (case.near)(a.index(), b.index()),
            _ => true,
        };
        if near && !cards.is_empty() && (case.leaves)(cards) {
            out.insert(zones.clone());
        }
        let too_many = case.id == "fifteens"
            && values(cards).iter().sum::<u8>() > 15
            && cards.iter().any(|card| card.rank != cards[0].rank);
        if cards.len() == case.most || too_many {
            return;
        }
        for (i, &(zone, card)) in tops.iter().enumerate() {
            zones.push(zone);
            cards.push(card);
            grow(case, &tops[i + 1..], zones, cards, out);
            zones.pop();
            cards.pop();
        }
    }
    let open_stock = case.id == "criss-cross";
    let tops: Vec<_> = (0..game.spec().zones.len() as u16)
        .map(ZoneId)
        .filter(|zone| match game.spec().zones[zone.index()].role {
            Tableau | Reserve | Waste => true,
            Pyramid => uncovered(game, *zone),
            Stock => open_stock,
            _ => false,
        })
        .filter_map(|zone| Some((zone, top(game, zone)?)))
        .collect();
    let mut out = BTreeSet::new();
    grow(case, &tops, &mut Vec::new(), &mut Vec::new(), &mut out);
    out
}

fn leaving(action: Action) -> Option<Vec<ZoneId>> {
    Some(match action {
        Action::Remove(zone) => vec![zone],
        Action::Pair(a, b) => vec![a, b],
        Action::RemoveGroup(group) => group.as_slice().to_vec(),
        _ => return None,
    })
}

/// What removing these cards must do to the board.
fn check_removal(game: &RuleGame, case: &Case, action: Action, zones: &[ZoneId]) {
    let id = case.id;
    let mut after = game.clone();
    after.apply(action).unwrap();
    let count = |game: &RuleGame, role| sizes(game, role).iter().sum::<usize>();
    assert_eq!(count(&after, Discard), count(game, Discard) + zones.len());
    let gaps = |game: &RuleGame, role| sizes(game, role).iter().filter(|&&n| n == 0).count();
    let from_stock = zones
        .iter()
        .filter(|zone| game.spec().zones[zone.index()].role == Stock)
        .count();
    let supply = count(game, Stock) - from_stock;
    let wanted = case.refilled.map_or(0, |role| {
        let emptied = zones
            .iter()
            .filter(|zone| {
                game.spec().zones[zone.index()].role == role && game.zone(**zone).len() == 1
            })
            .count();
        gaps(game, role) + emptied
    });
    assert_eq!(count(&after, Stock), supply - wanted.min(supply), "{id}");
    if let Some(role) = case.refilled {
        assert_eq!(gaps(&after, role), wanted.saturating_sub(supply), "{id}");
    }
}

#[test]
fn removing_games_follow_the_written_rules() {
    for case in cases() {
        let id = case.id;
        let mut won = 0;
        let mut kinds = BTreeSet::new();
        for seed in 0..60 {
            let game = start(id, seed);
            assert_eq!(sizes(&game, Tableau), case.columns, "{id}");
            assert_eq!(sizes(&game, Reserve), case.reserve, "{id}");
            let pyramid = if id == "giza" { 28 } else { 0 };
            assert_eq!(sizes(&game, Pyramid), vec![1; pyramid], "{id}");
            assert_eq!(sizes(&game, Stock).iter().sum::<usize>(), case.stock);
            for role in [Tableau, Reserve, Pyramid] {
                for zone in game.spec().zones_of(role) {
                    let open = game.zone(zone).iter().filter(|card| card.face_up);
                    let cards = game.zone(zone).len();
                    let hidden = case.hidden && role == Tableau;
                    assert_eq!(open.count(), if hidden { 1 } else { cards }, "{id}");
                }
            }
            play(id, seed, |game| {
                let left = sizes(game, Tableau)
                    .into_iter()
                    .chain(sizes(game, Reserve))
                    .chain(sizes(game, Pyramid))
                    .chain(sizes(game, Stock))
                    .chain(sizes(game, Waste))
                    .sum::<usize>();
                assert_eq!(game.outcome() == Outcome::Won, left == case.left, "{id}");
                if left == case.left {
                    won += 1;
                    return;
                }
                let actions = game.legal_actions();
                let mut legal = BTreeSet::new();
                for action in actions {
                    if let Some(zones) = leaving(action) {
                        kinds.insert(zones.len());
                        check_removal(game, &case, action, &zones);
                        assert!(legal.insert(zones), "{id}: {action:?} twice");
                    } else {
                        assert!(
                            matches!(action, Action::Draw | Action::DealRow | Action::Fill),
                            "{id}"
                        );
                    }
                }
                assert_eq!(legal, expected(game, &case), "{id}");
            });
        }
        println!("{id}: {won} won, groups of {kinds:?}");
        assert!(kinds.contains(&case.most.min(6)), "{id}: {kinds:?}");
        let easy = matches!(id, "suits-up" | "neptune");
        assert!(won > 0 || !easy, "{id} is never won");
    }
}

/// The columns of Nestor start without two cards of a rank.
#[test]
fn nestor_deals_no_rank_twice_to_a_column() {
    for seed in 0..60 {
        let game = start("nestor", seed);
        for zone in game.spec().zones_of(Tableau) {
            let ranks = game.zone(zone).iter().map(|card| card.card.rank.value());
            assert_eq!(ranks.collect::<BTreeSet<_>>().len(), 6, "{seed}");
        }
    }
}

/// The cards of these grids close up in reading order and the stock follows: at once,
/// or in Monte Carlo when the player asks for it.
#[test]
fn grids_close_their_gaps() {
    for id in ["simple-carlo", "neighbour", "monte-carlo"] {
        let mut game = start(id, 3);
        let zones = game.spec().zones_of(Tableau);
        let stock = game.spec().first_of(Stock).unwrap();
        let on_grid = |game: &RuleGame| -> Vec<_> {
            zones.iter().filter_map(|&zone| top(game, zone)).collect()
        };
        assert!(!game.can_apply(Action::Fill), "{id}");
        while let Some(&action) = game.legal_actions().first() {
            let mut coming: Vec<_> = game.zone(stock).iter().map(|card| card.card).collect();
            let gone = leaving(action).unwrap_or_default();
            let left = zones.iter().filter(|zone| !gone.contains(zone));
            coming.extend(left.rev().filter_map(|&zone| top(&game, zone)));
            coming.reverse();
            let kept = zones
                .iter()
                .map(|&zone| top(&game, zone).filter(|_| !gone.contains(&zone)));
            let kept: Vec<_> = kept.collect();
            game.apply(action).unwrap();
            let now: Vec<_> = zones.iter().map(|&zone| top(&game, zone)).collect();
            if id == "monte-carlo" && action != Action::Fill {
                assert_eq!(now, kept, "{id}");
                assert!(game.can_apply(Action::Fill) || game.is_won(), "{id}");
                game.apply(Action::Fill).unwrap();
            }
            coming.truncate(zones.len());
            assert_eq!(on_grid(&game), coming, "{id}");
            let first_gap = zones.iter().position(|&zone| top(&game, zone).is_none());
            assert_eq!(first_gap.unwrap_or(zones.len()), coming.len(), "{id}");
            assert!(!game.can_apply(Action::Fill), "{id}");
        }
    }
}

/// A top card leaves Aces Up when a higher one of its suit lies open. Any top card
/// may go to an empty column, and four Aces are left at the end.
#[test]
fn aces_up_follows_the_written_rules() {
    let high = |card: Card| (card.rank.value() + 11) % 13;
    for seed in 0..60 {
        let game = start("aces-up", seed);
        assert_eq!(sizes(&game, Tableau), [1; 4]);
        let columns = game.spec().zones_of(Tableau);
        play("aces-up", seed, |game| {
            let tops: Vec<_> = columns.iter().filter_map(|&z| top(game, z)).collect();
            let row = game.can_apply(Action::DealRow);
            assert_eq!(row, sizes(game, Stock) != [0]);
            let left = [Tableau, Stock].map(|role| sizes(game, role)).concat();
            let aces = tops.iter().filter(|card| card.rank == Rank::Ace);
            let done = left.iter().sum::<usize>() == 4 && aces.count() == 4;
            assert_eq!(game.outcome() == Outcome::Won, done);
            for &from in &columns {
                let card = top(game, from);
                let beaten = card.is_some_and(|card| {
                    let beats = |other: &Card| other.suit == card.suit && high(*other) > high(card);
                    tops.iter().any(beats)
                });
                assert_eq!(game.can_apply(Action::Remove(from)), beaten);
                for &to in &columns {
                    let moves = card.is_some() && top(game, to).is_none();
                    let action = Action::Move { from, to, count: 1 };
                    assert_eq!(game.can_apply(action), moves);
                    let two = Action::Move { from, to, count: 2 };
                    assert!(!game.can_apply(two));
                }
            }
        });
    }
    let win = |seed| {
        first_win(start("aces-up", seed), 200, 20, |game| {
            sizes(game, Discard)[0] as i64
        })
    };
    assert!((0..40).any(|seed| win(seed).is_some()));
}

/// The stock deals four cards in Suits Up, also onto empty columns, and turns
/// single cards once through in Criss Cross.
#[test]
fn stocks_deal_as_written() {
    let mut game = start("suits-up", 3);
    for rows in 1..=12 {
        game.apply(Action::DealRow).unwrap();
        assert_eq!(sizes(&game, Tableau), [rows + 1; 4]);
    }
    assert!(!game.can_apply(Action::DealRow));

    // The last two cards of Five Piles go to the two reserve places.
    let mut game = start("five-piles", 3);
    for rows in 1..=9 {
        game.apply(Action::DealRow).unwrap();
        assert_eq!(sizes(&game, Tableau), [rows + 1; 5]);
        assert_eq!(sizes(&game, Reserve), [0; 2]);
    }
    game.apply(Action::DealRow).unwrap();
    assert_eq!(sizes(&game, Tableau), [10; 5]);
    assert_eq!(sizes(&game, Reserve), [1; 2]);
    assert!(!game.can_apply(Action::DealRow));

    let mut game = start("links", 3);
    for turned in 1..=19 {
        game.apply(Action::Draw).unwrap();
        assert_eq!(sizes(&game, Waste), [turned]);
    }
    assert!(!game.can_apply(Action::Draw));

    let mut game = start("criss-cross", 3);
    let stock = game.spec().first_of(Stock).unwrap();
    for turned in 1..=48 {
        assert!(game.zone(stock).last().unwrap().face_up);
        game.apply(Action::Draw).unwrap();
        assert_eq!(sizes(&game, Waste), [turned]);
    }
    assert!(!game.can_apply(Action::Draw));
}

/// No column of Gay Gordons keeps more than two Jacks, and the swap changes
/// nothing else.
#[test]
fn gay_gordons_parts_three_jacks() {
    let jack = |card: &Card| card.rank == Rank::Jack;
    let mut swapped = 0;
    for seed in 0..3_000 {
        let game = start("gay-gordons", seed);
        let mut spec = (*registry::lookup_str("gay-gordons").unwrap().spec()).clone();
        spec.deal.pop();
        let plain = RuleGame::new(std::sync::Arc::new(spec), seed).unwrap();
        for zone in game.spec().zones_of(Tableau) {
            let cards = |game: &RuleGame| -> Vec<Card> {
                game.zone(zone).iter().map(|card| card.card).collect()
            };
            let (dealt, now) = (cards(&plain), cards(&game));
            assert!(now.iter().filter(|card| jack(card)).count() <= 2, "{seed}");
            let jacks: Vec<_> = (0..5).filter(|&at| jack(&dealt[at])).collect();
            let changed: Vec<_> = (0..5).filter(|&at| dealt[at] != now[at]).collect();
            let middle = if jacks.len() > 2 {
                &jacks[1..jacks.len() - 1]
            } else {
                &[]
            };
            assert_eq!(changed, middle, "{seed}");
            swapped += changed.len();
        }
    }
    assert!(swapped > 5, "{swapped}");
}

#[test]
fn beehive_follows_the_written_rules() {
    let id = "beehive";
    let (mut won, mut groups) = (0, 0);
    for seed in 0..40 {
        let game = start(id, seed);
        assert_eq!(sizes(&game, Tableau), [1; 6]);
        assert_eq!(sizes(&game, Reserve), [10]);
        assert_eq!(sizes(&game, Stock), [36]);
        assert_eq!(sizes(&game, Foundation), [0; 13]);
        play(id, seed, |game| {
            let home = sizes(game, Foundation);
            assert!(home.iter().all(|&cards| cards == 0 || cards == 4));
            let all = home.iter().sum::<usize>() == 52;
            assert_eq!(game.outcome() == Outcome::Won, all);
            won += usize::from(all);
            if all {
                return;
            }
            let reserve = game.zone(game.spec().first_of(Reserve).unwrap());
            for (at, card) in reserve.iter().rev().enumerate() {
                assert_eq!(card.face_up, at == 0);
            }
            let columns = game.spec().zones_of(Tableau);
            let sources = [Tableau, Waste, Reserve].map(|role| game.spec().zones_of(role));
            let zones = (0..game.spec().zones.len() as u16).map(ZoneId);
            for from in zones.clone() {
                for to in zones.clone() {
                    for count in 1..=4_u8 {
                        let pile = game.zone(from);
                        let Some(first) = pile.len().checked_sub(count.into()) else {
                            continue;
                        };
                        let moved = &pile[first..];
                        let alike = moved
                            .iter()
                            .all(|card| card.card.rank == moved[0].card.rank);
                        let fits = top(game, to).is_none_or(|card| card.rank == moved[0].card.rank);
                        let legal = from != to
                            && columns.contains(&to)
                            && sources.iter().any(|zones| zones.contains(&from))
                            && (count == 1 || columns.contains(&from))
                            && alike
                            && fits;
                        let action = Action::Move { from, to, count };
                        assert_eq!(game.can_apply(action), legal, "{action:?}");
                        groups += usize::from(legal && count > 1);
                    }
                }
            }
        });
    }
    println!("beehive: {won} won");
    assert!(groups > 0);
    assert!(won > 0);
}

/// Random play never wins Eighteens, because each Ace used in a group costs a
/// card that a court card needs.
#[test]
fn eighteens_can_be_won_with_every_ace_taken_alone() {
    let mut pick = 1_u64;
    let won = (0..400).any(|seed| {
        (0..40).any(|_| {
            let mut game = start("eighteens", seed);
            while game.outcome() == Outcome::Playing {
                let actions = game.legal_actions();
                if actions.is_empty() {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let ace = actions
                    .iter()
                    .find(|action| matches!(action, Action::Remove(_)));
                let any = actions[(pick >> 33) as usize % actions.len()];
                game.apply(*ace.unwrap_or(&any)).unwrap();
            }
            game.outcome() == Outcome::Won
        })
    });
    assert!(won);
}
