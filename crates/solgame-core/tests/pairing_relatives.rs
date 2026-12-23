//! Openings and rules of the games added in #878 that remove cards in pairs or
//! groups, and of Beehive, checked against rules written out here rather than
//! against the specs.
use std::collections::BTreeSet;

use solgame_core::engine::{
    registry, save::SaveGame, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};

use ZoneRole::{Discard, Foundation, Reserve, Stock, Tableau, Waste};

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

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
    /// Whether these cards leave together, or the one card alone.
    leaves: fn(&[Card]) -> bool,
    /// The most cards that ever leave together.
    most: usize,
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
        stock: 52 - count,
        leaves,
        most: 2,
        refilled: Some(Tableau),
        left,
    };
    let open = |id, columns, leaves| Case {
        id,
        columns,
        reserve: &[],
        stock: 0,
        leaves,
        most: 2,
        refilled: None,
        left: 0,
    };
    let fourteen: fn(&[Card]) -> bool = |cards| matches!(values(cards)[..], [a, b] if a + b == 14);
    vec![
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
            ..slots(
                "friday",
                10,
                |cards| match values(cards)[..] {
                    [13] => true,
                    [a, b] => a + b == 13,
                    _ => false,
                },
                0,
            )
        },
    ]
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
        if !cards.is_empty() && (case.leaves)(cards) {
            out.insert(zones.clone());
        }
        if cards.len() == case.most {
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
            assert_eq!(sizes(&game, Stock).iter().sum::<usize>(), case.stock);
            for role in [Tableau, Reserve] {
                for zone in game.spec().zones_of(role) {
                    assert!(game.zone(zone).iter().all(|card| card.face_up), "{id}");
                }
            }
            play(id, seed, |game| {
                let left = sizes(game, Tableau)
                    .into_iter()
                    .chain(sizes(game, Reserve))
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
                        assert!(matches!(action, Action::Draw | Action::DealRow), "{id}");
                    }
                }
                assert_eq!(legal, expected(game, &case), "{id}");
            });
        }
        println!("{id}: {won} won, groups of {kinds:?}");
        assert!(kinds.contains(&case.most), "{id}: {kinds:?}");
        let easy = matches!(id, "suits-up" | "neptune");
        assert!(won > 0 || !easy, "{id} is never won");
    }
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
