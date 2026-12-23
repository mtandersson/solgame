//! Signora and the other relatives of Terrace in #874, checked against rules
//! written out here rather than against the specs.

use solgame_core::engine::{
    registry, save::SaveGame, Action, CardState, Game as _, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};
use std::hash::{Hash, Hasher};
use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

#[derive(Clone, Copy, PartialEq)]
enum Build {
    Alternating,
    Suit,
    Any,
}

impl Build {
    /// Whether `high` follows `low`; the Ace comes after the King.
    fn follows(self, high: Card, low: Card) -> bool {
        low.rank.value() % 13 + 1 == high.rank.value()
            && match self {
                Self::Alternating => high.suit.is_red() != low.suit.is_red(),
                Self::Suit => high.suit == low.suit,
                Self::Any => true,
            }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Gaps {
    /// Filled at once from the waste, or from the stock without one.
    WasteFirst,
    StockFirst,
    /// Only the player fills them, and only from the waste.
    ByHand,
}

struct Written {
    id: &'static str,
    decks: usize,
    columns: usize,
    reserve: usize,
    dealt_base: bool,
    down: Build,
    up: Build,
    runs: bool,
    passes: usize,
    gaps: Gaps,
    /// The reserve may go to an empty column.
    reserve_in_gaps: bool,
}

fn games() -> Vec<Written> {
    use Build::{Alternating, Any, Suit};
    let game = |id, columns, reserve, dealt_base| Written {
        id,
        decks: 2,
        columns,
        reserve,
        dealt_base,
        down: Alternating,
        up: Alternating,
        runs: false,
        passes: 1,
        gaps: Gaps::WasteFirst,
        reserve_in_gaps: false,
    };
    vec![
        game("signora", 9, 11, false),
        game("falling-star", 8, 11, true),
        Written {
            gaps: Gaps::StockFirst,
            ..game("blondes-and-brunettes", 9, 10, true)
        },
        Written {
            down: Suit,
            up: Suit,
            runs: true,
            passes: 2,
            ..game("colonel", 10, 11, false)
        },
        Written {
            down: Any,
            up: Suit,
            ..game("roman", 9, 11, false)
        },
        Written {
            decks: 4,
            ..game("double-signora", 11, 21, false)
        },
        Written {
            gaps: Gaps::ByHand,
            ..game("wood", 8, 10, true)
        },
        Written {
            decks: 1,
            gaps: Gaps::StockFirst,
            reserve_in_gaps: true,
            ..game("balcony", 7, 7, true)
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

fn top(game: &RuleGame, role: ZoneRole) -> Option<Card> {
    piles(game, role).concat().last().map(|state| state.card)
}

fn base(game: &RuleGame) -> Option<Rank> {
    let homes = piles(game, Foundation).concat();
    homes.first().map(|state| state.card.rank)
}

impl Written {
    fn check_moves(&self, game: &RuleGame) {
        let spec = game.spec();
        let base = base(game);
        for (from, zone) in spec.zones.iter().enumerate() {
            let source = game.zone(ZoneId(from as u16));
            for count in 1..=source.len() {
                let run = &source[source.len() - count..];
                let lead = run[0].card;
                let movable = matches!(zone.role, Tableau | Waste | Reserve)
                    && run.iter().all(|card| card.face_up)
                    && (count == 1
                        || self.runs
                            && zone.role == Tableau
                            && run
                                .windows(2)
                                .all(|pair| self.down.follows(pair[0].card, pair[1].card)));
                for (to, destination) in spec.zones.iter().enumerate() {
                    let target = game.zone(ZoneId(to as u16));
                    let fits = match (destination.role, target.last()) {
                        (Tableau, Some(top)) => {
                            zone.role != Reserve && self.down.follows(top.card, lead)
                        }
                        (Tableau, None) => match zone.role {
                            Reserve => self.reserve_in_gaps,
                            Tableau => self.gaps != Gaps::ByHand,
                            _ => true,
                        },
                        (Foundation, last) => {
                            count == 1
                                && destination.fixed_suit.is_none_or(|suit| suit == lead.suit)
                                && match last {
                                    None => base.is_none_or(|rank| rank == lead.rank),
                                    Some(top) => {
                                        target.len() < 13 && self.up.follows(lead, top.card)
                                    }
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
fn openings_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let game = start(id, 6);
        assert_eq!(piles(&game, Tableau).len(), written.columns, "{id}");
        assert!(piles(&game, Tableau).iter().all(|pile| pile.len() == 1));
        assert_eq!(piles(&game, Reserve).len(), 1, "{id}");
        assert_eq!(held(&game, Reserve), written.reserve, "{id}");
        assert!([Tableau, Reserve, Foundation]
            .iter()
            .flat_map(|&role| piles(&game, role).concat())
            .all(|card| card.face_up));
        assert_eq!(piles(&game, Foundation).len(), 4 * written.decks, "{id}");
        let homes = usize::from(written.dealt_base);
        assert_eq!(held(&game, Foundation), homes, "{id}");
        let left = 52 * written.decks - written.columns - written.reserve - homes;
        assert_eq!(held(&game, Stock), left, "{id}");
        assert_eq!(held(&game, Waste), 0, "{id}");
    }
}

#[test]
fn moves_and_gaps_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let (mut from_waste, mut from_stock, mut open) = (0, 0, 0);
        for seed in 0..6_u64 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            for turn in 0..260_usize {
                written.check_moves(&game);
                let legal = game.legal_actions();
                if legal.is_empty() {
                    break;
                }
                let action = legal[(turn * 7 + seed as usize) % legal.len()];
                let (waste, stock) = (top(&game, Waste), top(&game, Stock));
                let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
                let cleared = match action {
                    Action::Move { from, count, .. }
                        if role(from) == Tableau && game.zone(from).len() == usize::from(count) =>
                    {
                        Some(from)
                    }
                    _ => None,
                };
                game.apply(action).unwrap();
                save.actions.push(action);
                if let Some(column) = cleared {
                    let filled = game.zone(column).iter().map(|state| state.card);
                    let expected = match written.gaps {
                        Gaps::WasteFirst => waste.or(stock),
                        Gaps::StockFirst => stock.or(waste),
                        Gaps::ByHand => None,
                    };
                    assert_eq!(filled.collect::<Vec<_>>(), Vec::from_iter(expected), "{id}");
                    from_waste += usize::from(expected.is_some() && expected == waste);
                    from_stock += usize::from(expected.is_some() && expected == stock);
                    open += usize::from(expected.is_none());
                }
            }
            let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}");
        }
        match written.gaps {
            Gaps::WasteFirst => assert!(from_waste > 0, "{id}"),
            Gaps::StockFirst => assert!(from_stock > 0, "{id}"),
            Gaps::ByHand => assert!(open > 0, "{id}"),
        }
    }
}

#[test]
fn the_stock_lasts_as_many_passes_as_written() {
    for written in games() {
        let mut game = start(written.id, 3);
        let cards = held(&game, Stock);
        for pass in 0..written.passes {
            if pass > 0 {
                game.apply(Action::Draw).unwrap();
                assert_eq!(held(&game, Stock), cards, "{}", written.id);
            }
            for turned in 1..=cards {
                game.apply(Action::Draw).unwrap();
                assert_eq!(held(&game, Waste), turned, "{}", written.id);
            }
        }
        assert!(!game.can_apply(Action::Draw), "{}", written.id);
    }
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame, written: &Written) -> i64 {
    let ordered: i64 = piles(game, Tableau)
        .iter()
        .flat_map(|column| column.windows(2))
        .map(
            |pair| match written.down.follows(pair[0].card, pair[1].card) {
                true => 3,
                false => -3,
            },
        )
        .sum();
    12 * held(game, Foundation) as i64 + ordered
        - 25 * held(game, Reserve) as i64
        - 6 * held(game, Waste) as i64
        - held(game, Stock) as i64
        - 25 * i64::from(game.redeals_used())
}

/// A player that follows the most promising lines side by side.
fn wins(written: &Written, seed: u64, width: usize) -> bool {
    let mut seen = std::collections::HashSet::new();
    let mut lines = vec![start(written.id, seed)];
    for _ in 0..700 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                game.apply(action).unwrap();
                if game.is_won() {
                    return true;
                }
                let mut hash = std::hash::DefaultHasher::new();
                game.redeals_used().hash(&mut hash);
                for zone in 0..game.spec().zones.len() {
                    for state in game.zone(ZoneId(zone as u16)) {
                        (zone, state.card).hash(&mut hash);
                    }
                }
                if seen.insert(hash.finish()) {
                    next.push((worth(game, written), line, action));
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
        ("signora", 1, 12),
        ("falling-star", 5, 12),
        ("blondes-and-brunettes", 1, 12),
        ("colonel", 2, 12),
        ("roman", 124, 20),
        ("double-signora", 2, 12),
        ("wood", 1, 12),
        ("balcony", 1, 12),
    ];
    for (written, (id, seed, width)) in games().iter().zip(found) {
        assert_eq!(written.id, id);
        assert!(wins(written, seed, width), "{id}");
    }
}
