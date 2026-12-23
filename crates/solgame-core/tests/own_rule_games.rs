//! Games that need a rule of their own, checked against rules written out here
//! rather than against the specs.

use solgame_core::engine::{
    registry, save::SaveGame, Action, CardState, Game as _, IllegalMove, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<CardState>> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&z| game.zone(z).to_vec()).collect()
}

fn heights(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    piles(game, role).iter().map(Vec::len).collect()
}

/// The written rules of one game: may `run` go on this pile?
struct Written {
    id: &'static str,
    /// Which card lies on which in a column.
    builds: fn(Card, Card) -> bool,
    /// What starts an empty column, given the rank that starts the homes.
    starts_column: fn(Card, Rank) -> bool,
    /// Which card follows which at home.
    home: fn(Card, Card) -> bool,
}

fn red_on_black(a: Card, b: Card) -> bool {
    a.suit.is_red() != b.suit.is_red()
}

/// The rank after this one, going from King to Ace.
fn after(rank: Rank) -> u8 {
    rank.value() % 13 + 1
}

const WRITTEN: [Written; 4] = [
    Written {
        id: "agnes-bernauer",
        builds: |upper, lower| {
            red_on_black(upper, lower) && after(upper.rank) == lower.rank.value()
        },
        starts_column: |card, base| after(card.rank) == base.value(),
        home: |upper, lower| upper.suit == lower.suit && after(lower.rank) == upper.rank.value(),
    },
    Written {
        id: "usk",
        builds: |upper, lower| {
            red_on_black(upper, lower) && upper.rank.value() + 1 == lower.rank.value()
        },
        starts_column: |card, _| card.rank == Rank::King,
        home: |upper, lower| {
            upper.suit == lower.suit && upper.rank.value() == lower.rank.value() + 1
        },
    },
    Written {
        id: "swiss",
        // The Ace counts as fourteen everywhere.
        builds: |upper, lower| {
            let high = |card: Card| (card.rank.value() + 11) % 13;
            red_on_black(upper, lower) && high(upper) + 1 == high(lower)
        },
        starts_column: |card, _| card.rank == Rank::Ace,
        home: |upper, lower| {
            let high = |card: Card| (card.rank.value() + 11) % 13;
            upper.suit == lower.suit && high(upper) == high(lower) + 1
        },
    },
    Written {
        id: "bureau",
        builds: |upper, lower| {
            red_on_black(upper, lower) && upper.rank.value() + 1 == lower.rank.value()
        },
        starts_column: |_, _| false,
        home: |upper, lower| {
            red_on_black(upper, lower) && upper.rank.value() == lower.rank.value() + 1
        },
    },
];

fn first_rank(game: &RuleGame) -> Rank {
    match game.spec().id.as_str() {
        "agnes-bernauer" => {
            let homes = piles(game, Foundation);
            homes.iter().find_map(|h| h.first()).unwrap().card.rank
        }
        "swiss" => Rank::Two,
        _ => Rank::Ace,
    }
}

#[test]
fn moves_match_the_written_rules() {
    for written in &WRITTEN {
        for seed in 0..6 {
            let mut game = start(written.id, seed);
            for turn in 0..160_usize {
                compare(&game, written);
                let actions = game.legal_actions();
                if actions.is_empty() {
                    break;
                }
                game.apply(actions[(turn * 7 + 3) % actions.len()]).unwrap();
            }
        }
    }
}

fn compare(game: &RuleGame, written: &Written) {
    let spec = game.spec();
    let base = first_rank(game);
    for from in 0..spec.zones.len() {
        let source = game.zone(ZoneId(from as u16));
        let role = spec.zones[from].role;
        for count in 1..=source.len() {
            let run = &source[source.len() - count..];
            let ordered = run.iter().all(|card| card.face_up)
                && run
                    .windows(2)
                    .all(|p| (written.builds)(p[1].card, p[0].card));
            for to in 0..spec.zones.len() {
                let target = game.zone(ZoneId(to as u16));
                let lead = run[0].card;
                let allowed = from != to
                    && ordered
                    && (count == 1 || role == Tableau)
                    && matches!(role, Tableau | Waste | Reserve)
                    && match spec.zones[to].role {
                        Tableau => target.last().map_or_else(
                            || (written.starts_column)(lead, base),
                            |top| (written.builds)(lead, top.card),
                        ),
                        Foundation => {
                            count == 1
                                && spec.zones[to].fixed_suit.is_none_or(|s| s == lead.suit)
                                && target.len() < 13
                                && target
                                    .last()
                                    .map_or(lead.rank == base, |top| (written.home)(lead, top.card))
                        }
                        _ => false,
                    };
                let action = Action::Move {
                    from: ZoneId(from as u16),
                    count: count as u8,
                    to: ZoneId(to as u16),
                };
                assert_eq!(
                    game.can_apply(action) && !game.is_won(),
                    allowed && !game.is_won(),
                    "{}: {action:?}",
                    written.id
                );
            }
        }
    }
}

#[test]
fn openings_match_the_written_rules() {
    let game = start("agnes-bernauer", 4);
    assert_eq!(heights(&game, Tableau), [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(heights(&game, Reserve), [1; 7]);
    assert_eq!(heights(&game, Stock), [16]);
    assert_eq!(heights(&game, Foundation).iter().sum::<usize>(), 1);

    let game = start("swiss", 4);
    assert_eq!(heights(&game, Tableau), [1, 2, 3, 4, 5, 4, 3, 2, 1]);
    assert_eq!(heights(&game, Stock), [27]);
    for column in piles(&game, Tableau) {
        let open = column.iter().filter(|card| card.face_up).count();
        assert!(open == 1 && column.last().unwrap().face_up);
    }

    let game = start("bureau", 4);
    assert_eq!(heights(&game, Tableau), [4; 13]);
    assert_eq!(heights(&game, Stock), [52]);
    assert_eq!(heights(&game, Foundation), [0; 8]);
    for column in piles(&game, Tableau) {
        let open: Vec<_> = column.iter().map(|card| card.face_up).collect();
        assert_eq!(open, [false, true, false, true]);
    }
}

#[test]
fn agnes_bernauer_deals_the_stock_onto_its_reserves() {
    let mut game = start("agnes-bernauer", 2);
    for (left, reserves) in [(9, [2; 7]), (2, [3; 7]), (0, [4, 4, 3, 3, 3, 3, 3])] {
        game.apply(Action::DealRow).unwrap();
        assert_eq!(heights(&game, Stock), [left]);
        assert_eq!(heights(&game, Reserve), reserves);
    }
    assert!(piles(&game, Reserve)
        .concat()
        .iter()
        .all(|card| card.face_up));
    assert!(game.apply(Action::DealRow).is_err());
}

/// The columns of a redeal by rows, worked out one card at a time.
fn by_rows(cards: &[Card], shape: &[usize]) -> Vec<Vec<Card>> {
    let mut cards = cards.iter();
    let mut columns = vec![Vec::new(); shape.len()];
    for row in 0..8 {
        for (column, &height) in columns.iter_mut().zip(shape) {
            if row < height {
                column.extend(cards.next());
            }
        }
    }
    columns
}

fn faces(piles: &[Vec<CardState>]) -> Vec<Vec<Card>> {
    let face = |pile: &Vec<CardState>| pile.iter().map(|state| state.card).collect();
    piles.iter().map(face).collect()
}

#[test]
fn usk_gathers_its_columns_once_and_deals_them_in_order() {
    const SHAPE: [usize; 10] = [8, 8, 8, 7, 6, 5, 4, 3, 2, 1];
    for seed in 0..12 {
        let mut game = start("usk", seed);
        assert_eq!(heights(&game, Tableau), SHAPE);
        let mut save = SaveGame::new(game.deal_id());
        for turn in 0..25_usize {
            let moves: Vec<_> = game
                .legal_actions()
                .into_iter()
                .filter(|&action| action != Action::Redeal)
                .collect();
            let Some(&action) = moves.get((turn * 5) % moves.len().max(1)) else {
                break;
            };
            game.apply(action).unwrap();
            save.actions.push(action);
        }
        let before = game.clone();
        let gathered = faces(&piles(&game, Tableau)).concat();
        assert!(game.legal_actions().contains(&Action::Redeal));
        game.apply(Action::Redeal).unwrap();
        save.actions.push(Action::Redeal);
        assert_eq!(faces(&piles(&game, Tableau)), by_rows(&gathered, &SHAPE));
        assert_eq!(game.check(Action::Redeal), Err(IllegalMove::NoRedeals));
        assert!(!game.legal_actions().contains(&Action::Redeal));

        let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
        assert_eq!(saved.replay().unwrap().view(), game.view());
        assert!(game.undo());
        assert_eq!(game.view(), before.view());
        assert!(game.can_apply(Action::Redeal));
    }
}

/// A simple player that never undoes; how often it wins shows that a game can be won.
fn play(id: &str, seed: u64) -> bool {
    let mut game = start(id, seed);
    for _ in 0..500 {
        if game.is_won() {
            return true;
        }
        let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
        let appeal = |action: &Action| match *action {
            Action::Move { from, to, count } => match (role(from), role(to)) {
                (Foundation, _) | (_, Cell) => 0,
                (_, Foundation) => 9,
                (Reserve, _) => 7,
                (Waste, _) => 5,
                _ => {
                    let below = game.zone(from).len() - usize::from(count);
                    match below.checked_sub(1).map(|top| game.zone(from)[top]) {
                        Some(card) if !card.face_up => 8,
                        // Uncover the next card, unless the run only changes places.
                        Some(card) => {
                            let lead = game.zone(from)[below];
                            let same = card.card.rank.value() == lead.card.rank.value() + 1
                                && card.card.suit.is_red() != lead.card.suit.is_red();
                            if same {
                                0
                            } else {
                                6
                            }
                        }
                        None if game.zone(to).is_empty() => 0,
                        None => 6,
                    }
                }
            },
            Action::Redeal => 1,
            Action::CompoundMove { .. } => 0,
            _ => 2,
        };
        let best = game.legal_actions().into_iter().max_by_key(appeal);
        match best {
            Some(action) if appeal(&action) > 0 => game.apply(action).unwrap(),
            _ => return false,
        };
    }
    game.is_won()
}

#[test]
fn every_game_can_be_won() {
    for written in &WRITTEN {
        assert!(
            (0..1000).any(|seed| play(written.id, seed)),
            "{}",
            written.id
        );
    }
}
