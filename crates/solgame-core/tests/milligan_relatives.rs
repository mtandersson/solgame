//! Miss Milligan and its relatives of #867, checked against rules written out
//! here rather than against the specs.

use solgame_core::engine::{
    registry, save::SaveGame, Action, CardState, Game as _, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};
use std::hash::{Hash, Hasher};
use ZoneRole::{Cell, Foundation, Stock, Tableau};

#[derive(Clone, Copy, PartialEq)]
enum Aside {
    Nothing,
    /// One card or run, once the stock has run out.
    Pocket,
    /// One card each, from the start.
    Cells(usize),
}

#[derive(Clone, Copy, PartialEq)]
enum Return {
    Never,
    Always,
    AfterStock,
}

#[derive(Clone)]
struct Written {
    id: &'static str,
    decks: usize,
    /// Cards and open cards of each column.
    columns: Vec<(usize, usize)>,
    kings_only: bool,
    aside: Aside,
    back: Return,
    /// Any open card moves with everything on it.
    any_tail: bool,
}

fn games() -> Vec<Written> {
    let game = |id, columns, kings_only, back| Written {
        id,
        decks: 2,
        columns: vec![(1, 1); columns],
        kings_only,
        aside: Aside::Nothing,
        back,
        any_tail: false,
    };
    vec![
        Written {
            aside: Aside::Pocket,
            ..game("miss-milligan", 8, true, Return::Always)
        },
        Written {
            aside: Aside::Pocket,
            ..game("imperial-guards", 8, false, Return::Always)
        },
        game("giant", 8, false, Return::AfterStock),
        game("millie", 8, false, Return::Never),
        Written {
            columns: vec![(3, 3); 8],
            ..game("titan", 8, false, Return::Always)
        },
        Written {
            decks: 1,
            ..game("little-milligan", 7, true, Return::Never)
        },
        Written {
            decks: 1,
            ..game("little-giant", 6, false, Return::Never)
        },
        Written {
            aside: Aside::Cells(4),
            ..game("milligan-cell", 8, true, Return::Never)
        },
        Written {
            columns: (1..=8).map(|height| (height, 1)).collect(),
            any_tail: true,
            ..game("milligan-yukon", 8, true, Return::Never)
        },
    ]
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<CardState>> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&z| game.zone(z).to_vec()).collect()
}

fn held(game: &RuleGame, role: ZoneRole) -> usize {
    piles(game, role).iter().map(Vec::len).sum()
}

fn builds(upper: Card, lower: Card) -> bool {
    upper.rank.value() + 1 == lower.rank.value() && upper.suit.is_red() != lower.suit.is_red()
}

impl Written {
    fn check_moves(&self, game: &RuleGame) {
        let spec = game.spec();
        let dealt_out = held(game, Stock) == 0;
        for (from, zone) in spec.zones.iter().enumerate() {
            let source = game.zone(ZoneId(from as u16));
            for count in 1..=source.len() {
                let run = &source[source.len() - count..];
                let lead = run[0].card;
                let ordered = run
                    .windows(2)
                    .all(|pair| builds(pair[1].card, pair[0].card));
                let movable = run.iter().all(|card| card.face_up)
                    && match zone.role {
                        Tableau => ordered || self.any_tail,
                        Cell => count == source.len(),
                        Foundation => {
                            count == 1
                                && match self.back {
                                    Return::Never => false,
                                    Return::Always => true,
                                    Return::AfterStock => dealt_out,
                                }
                        }
                        _ => false,
                    };
                for (to, destination) in spec.zones.iter().enumerate() {
                    let target = game.zone(ZoneId(to as u16));
                    let fits = match destination.role {
                        Tableau => match target.last() {
                            Some(top) => builds(lead, top.card),
                            None => !self.kings_only || lead.rank == Rank::King,
                        },
                        Foundation => {
                            zone.role != Foundation
                                && count == 1
                                && destination.fixed_suit.is_none_or(|suit| suit == lead.suit)
                                && match target.last() {
                                    None => lead.rank == Rank::Ace,
                                    Some(top) => {
                                        top.card.suit == lead.suit
                                            && top.card.rank.value() + 1 == lead.rank.value()
                                    }
                                }
                        }
                        Cell => {
                            zone.role == Tableau
                                && target.is_empty()
                                && match self.aside {
                                    Aside::Pocket => dealt_out,
                                    _ => count == 1,
                                }
                        }
                        _ => false,
                    };
                    let action = Action::Move {
                        from: ZoneId(from as u16),
                        count: count as u8,
                        to: ZoneId(to as u16),
                    };
                    assert_eq!(
                        game.can_apply(action),
                        from != to && movable && fits && !game.is_won(),
                        "{}: {action:?}",
                        self.id
                    );
                }
            }
        }
    }
}

#[test]
fn openings_and_deals_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let mut game = start(id, 6);
        let shape: Vec<_> = piles(&game, Tableau)
            .iter()
            .map(|pile| (pile.len(), pile.iter().filter(|card| card.face_up).count()))
            .collect();
        assert_eq!(shape, written.columns, "{id}");
        assert!(piles(&game, Tableau)
            .iter()
            .all(|pile| pile.last().unwrap().face_up));
        let aside = match written.aside {
            Aside::Nothing => 0,
            Aside::Pocket => 1,
            Aside::Cells(count) => count,
        };
        assert_eq!(piles(&game, Cell), vec![vec![]; aside], "{id}");
        assert_eq!(piles(&game, Foundation), vec![vec![]; 4 * written.decks]);
        let dealt: usize = written.columns.iter().map(|column| column.0).sum();
        let mut left = 52 * written.decks - dealt;
        assert_eq!(held(&game, Stock), left, "{id}");

        // Every deal lays one open card on each column; the last may be short.
        while left > 0 {
            let before = piles(&game, Tableau);
            game.apply(Action::DealRow).unwrap();
            let after = piles(&game, Tableau);
            let row = left.min(before.len());
            for (i, (old, new)) in before.iter().zip(&after).enumerate() {
                assert_eq!(new.len(), old.len() + usize::from(i < row), "{id}");
                assert!(new.last().unwrap().face_up, "{id}");
            }
            left -= row;
            assert_eq!(held(&game, Stock), left, "{id}");
        }
        assert!(!game.can_apply(Action::DealRow), "{id}");
    }
}

/// Keep dealing and playing, so that the stock runs out and the pocket is used.
#[test]
fn moves_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let (mut aside, mut runs, mut returned) = (0, 0, 0);
        for seed in 0..4_u64 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            for turn in 0..160_usize {
                written.check_moves(&game);
                let legal: Vec<_> = game
                    .legal_actions()
                    .into_iter()
                    .filter(|action| !matches!(action, Action::CompoundMove { .. }))
                    .collect();
                if legal.is_empty() {
                    break;
                }
                let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
                let filling = legal
                    .iter()
                    .copied()
                    .filter(|a| matches!(*a, Action::Move { to, .. } if role(to) == Cell))
                    .max_by_key(|a| match a {
                        Action::Move { count, .. } => *count,
                        _ => 0,
                    });
                let action = filling
                    .filter(|_| turn % 3 == 0)
                    .unwrap_or(legal[(turn * 7 + seed as usize) % legal.len()]);
                if let Action::Move { from, count, to } = action {
                    aside += usize::from(role(to) == Cell);
                    runs += usize::from(role(to) == Cell && count > 1);
                    returned += usize::from(role(from) == Foundation);
                }
                let before = game.clone();
                game.apply(action).unwrap();
                assert!(game.undo());
                assert_eq!(game.view(), before.view(), "{id}");
                game.apply(action).unwrap();
                save.actions.push(action);
            }
            let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}");
        }
        assert_eq!(aside > 0, written.aside != Aside::Nothing, "{id}");
        assert_eq!(runs > 0, written.aside == Aside::Pocket, "{id}");
        assert!(returned == 0 || written.back != Return::Never, "{id}");
    }
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame) -> i64 {
    let columns = piles(game, Tableau);
    let ordered: i64 = columns
        .iter()
        .flat_map(|column| column.windows(2))
        .map(|pair| match pair[0].face_up {
            false => -10,
            true if builds(pair[1].card, pair[0].card) => 4,
            true => -4,
        })
        .sum();
    let empty = columns.iter().filter(|column| column.is_empty()).count() as i64;
    20 * held(game, Foundation) as i64 + ordered + 3 * empty
        - held(game, Stock) as i64
        - 2 * held(game, Cell) as i64
}

/// A player that follows the most promising lines side by side.
fn wins(id: &str, seed: u64, width: usize) -> bool {
    let mut seen = std::collections::HashSet::new();
    let mut lines = vec![start(id, seed)];
    for _ in 0..400 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                if matches!(action, Action::CompoundMove { .. }) {
                    continue;
                }
                game.apply(action).unwrap();
                if game.is_won() {
                    return true;
                }
                let mut hash = std::hash::DefaultHasher::new();
                for zone in 0..game.spec().zones.len() {
                    for state in game.zone(ZoneId(zone as u16)) {
                        (zone, state.card).hash(&mut hash);
                    }
                }
                if seen.insert(hash.finish()) {
                    next.push((worth(game), line, action));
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
    false
}

/// Seeds that the player above wins while it follows few lines.
#[test]
fn every_game_can_be_won() {
    let found = [
        ("miss-milligan", 3),
        ("imperial-guards", 7),
        ("giant", 7),
        ("millie", 7),
        ("titan", 4),
        ("little-milligan", 5),
        ("little-giant", 1),
        ("milligan-cell", 2),
        ("milligan-yukon", 2),
    ];
    for (written, (id, seed)) in games().iter().zip(found) {
        assert_eq!(written.id, id);
        assert!(wins(id, seed, 40), "{id}");
    }
}
