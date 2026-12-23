//! The fans, Cruel relatives and gardens of #876, checked against rules
//! written out here rather than against the specs.

use solgame_core::engine::{
    registry, save::SaveGame, Action, CardState, Game as _, IllegalMove, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};
use std::hash::{Hash, Hasher};
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau};

#[derive(Clone, Copy, PartialEq)]
enum Build {
    Alternating,
    Suit,
    SuitBothWays,
    Any,
}

impl Build {
    fn holds(self, upper: Card, lower: Card) -> bool {
        let (u, l) = (upper.rank.value(), lower.rank.value());
        let down = u + 1 == l;
        match self {
            Self::Alternating => down && upper.suit.is_red() != lower.suit.is_red(),
            Self::Suit => down && upper.suit == lower.suit,
            Self::SuitBothWays => (down || l + 1 == u) && upper.suit == lower.suit,
            Self::Any => down,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Gap {
    Never,
    King,
    Any,
    /// Three cards from the stock at once.
    Stock,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Redeal {
    None,
    /// Shuffled together with any stock, at any time, and dealt in threes.
    Shuffled,
    /// In fours, each column gathered from its top card.
    FoursFromTop,
    FoursFromBottom,
    /// Gathered from the bottom card, dealt by rows, Kings to the bottom.
    RowsKingsDown,
    /// The same with only the last cards open, Kings where they fall.
    RowsHidden,
}

struct Written {
    id: &'static str,
    decks: usize,
    heights: Vec<usize>,
    hidden: bool,
    aces_home: bool,
    build: Build,
    runs: bool,
    gap: Gap,
    cells: usize,
    most: usize,
    reserve: usize,
    redeal: Redeal,
    redeals: Option<u8>,
}

fn games() -> Vec<Written> {
    use Build::{Alternating, Any, Suit, SuitBothWays};
    let fan = |id, heights, build, redeal, redeals| Written {
        id,
        decks: 1,
        heights,
        hidden: false,
        aces_home: false,
        build,
        runs: false,
        gap: Gap::Never,
        cells: 0,
        most: 99,
        reserve: 0,
        redeal,
        redeals,
    };
    let garden = |id, heights: Vec<usize>, build| Written {
        reserve: 52 - heights.iter().sum::<usize>(),
        runs: true,
        gap: Gap::Any,
        ..fan(id, heights, build, Redeal::None, None)
    };
    let small = || [vec![3; 16], vec![2; 2]].concat();
    vec![
        fan(
            "linus",
            [vec![3; 17], vec![1]].concat(),
            Alternating,
            Redeal::Shuffled,
            Some(2),
        ),
        Written {
            gap: Gap::King,
            cells: 2,
            most: 3,
            ..fan("lucky-fan", small(), Suit, Redeal::None, None)
        },
        Written {
            decks: 2,
            gap: Gap::Stock,
            ..fan(
                "intelligence",
                vec![3; 18],
                SuitBothWays,
                Redeal::Shuffled,
                Some(2),
            )
        },
        fan("ripple-fan", vec![4; 13], Suit, Redeal::FoursFromTop, None),
        Written {
            decks: 2,
            aces_home: true,
            ..fan("unusual", vec![4; 24], Suit, Redeal::FoursFromTop, None)
        },
        Written {
            aces_home: true,
            runs: true,
            ..fan(
                "perseverance",
                vec![4; 12],
                Suit,
                Redeal::FoursFromBottom,
                None,
            )
        },
        Written {
            aces_home: true,
            runs: true,
            ..fan(
                "perseverance-by-rows",
                vec![4; 12],
                Suit,
                Redeal::RowsKingsDown,
                Some(2),
            )
        },
        Written {
            hidden: true,
            ..fan(
                "demon-fan",
                small(),
                Alternating,
                Redeal::RowsHidden,
                Some(6),
            )
        },
        garden("arizona", vec![6; 6], Any),
        garden("phoenix", vec![6; 6], Alternating),
        garden("northwest-territory", (1..=8).collect(), Alternating),
        garden("klondike-territory", (1..=7).collect(), Alternating),
    ]
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<CardState>> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&z| game.zone(z).to_vec()).collect()
}

fn faces(piles: &[Vec<CardState>]) -> Vec<Vec<Card>> {
    let face = |state: &CardState| state.card;
    piles
        .iter()
        .map(|pile| pile.iter().map(face).collect())
        .collect()
}

fn held(game: &RuleGame, role: ZoneRole) -> usize {
    piles(game, role).iter().map(Vec::len).sum()
}

fn is_king(card: &Card) -> bool {
    card.rank == Rank::King
}

impl Written {
    fn check_moves(&self, game: &RuleGame) {
        let spec = game.spec();
        let spaces = piles(game, Cell).iter().filter(|c| c.is_empty()).count();
        for (from, zone) in spec.zones.iter().enumerate() {
            let source = game.zone(ZoneId(from as u16));
            for count in 1..=source.len() {
                let run = &source[source.len() - count..];
                let lead = run[0].card;
                let together = zone.role == Tableau
                    && run
                        .windows(2)
                        .all(|pair| self.build.holds(pair[1].card, pair[0].card))
                    && (self.runs || count <= spaces + 1 && self.cells > 0);
                let movable = matches!(zone.role, Tableau | Cell | Reserve)
                    && run.iter().all(|card| card.face_up)
                    && (count == 1 || together);
                for (to, destination) in spec.zones.iter().enumerate() {
                    let target = game.zone(ZoneId(to as u16));
                    let fits = match (destination.role, target.last()) {
                        (Tableau, Some(top)) => {
                            self.build.holds(lead, top.card) && target.len() + count <= self.most
                        }
                        (Tableau, None) => {
                            count <= self.most
                                && match self.gap {
                                    Gap::Never | Gap::Stock => false,
                                    Gap::King => is_king(&lead),
                                    Gap::Any => true,
                                }
                        }
                        (Foundation, last) => {
                            count == 1
                                && destination.fixed_suit.is_none_or(|suit| suit == lead.suit)
                                && match last {
                                    None => lead.rank == Rank::Ace,
                                    Some(top) => {
                                        top.card.suit == lead.suit
                                            && top.card.rank.value() + 1 == lead.rank.value()
                                    }
                                }
                        }
                        (Cell, None) => count == 1,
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

    /// The columns a redeal must leave, or `None` where it shuffles.
    fn after_redeal(&self, columns: &[Vec<Card>]) -> Option<Vec<Vec<Card>>> {
        let from_top = || columns.iter().flat_map(|c| c.iter().rev().copied());
        let gathered = columns.concat();
        let mut dealt = vec![Vec::new(); columns.len()];
        match self.redeal {
            Redeal::FoursFromTop => {
                for (i, card) in from_top().enumerate() {
                    // The first card gathered lies on top again.
                    dealt[i / 4].insert(0, card);
                }
            }
            Redeal::FoursFromBottom => {
                for (i, card) in gathered.into_iter().enumerate() {
                    dealt[i / 4].push(card);
                }
            }
            Redeal::RowsKingsDown | Redeal::RowsHidden => {
                let mut cards = gathered.into_iter();
                for row in 0..4 {
                    for (column, &height) in dealt.iter_mut().zip(&self.heights) {
                        if row < height {
                            column.extend(cards.next());
                        }
                    }
                }
                if self.redeal == Redeal::RowsKingsDown {
                    for column in &mut dealt {
                        let (kings, others): (Vec<_>, Vec<_>) =
                            column.iter().copied().partition(is_king);
                        *column = [kings, others].concat();
                    }
                }
            }
            _ => return None,
        }
        Some(dealt)
    }

    fn check_redeal(&self, before: &RuleGame, after: &RuleGame) {
        let id = self.id;
        let (old, new) = (
            faces(&piles(before, Tableau)),
            faces(&piles(after, Tableau)),
        );
        if let Some(expected) = self.after_redeal(&old) {
            assert_eq!(new, expected, "{id}");
        } else {
            let mut cards = [old.concat(), faces(&piles(before, Stock)).concat()].concat();
            let order = cards.clone();
            let mut dealt = [new.concat(), faces(&piles(after, Stock)).concat()].concat();
            let heights: Vec<_> = new.iter().map(Vec::len).collect();
            let expected = (0..new.len()).map(|i| cards.len().saturating_sub(3 * i).min(3));
            assert_eq!(heights, expected.collect::<Vec<_>>(), "{id}");
            if cards.len() > 6 {
                assert_ne!(dealt, order, "{id}");
            }
            cards.sort_by_key(|card| format!("{card:?}"));
            dealt.sort_by_key(|card| format!("{card:?}"));
            assert_eq!(cards, dealt, "{id}");
        }
        for column in piles(after, Tableau) {
            let open = column.iter().filter(|card| card.face_up).count();
            let expected = if self.hidden {
                1.min(column.len())
            } else {
                column.len()
            };
            assert_eq!(open, expected, "{id}");
        }
        assert!(piles(after, Stock).concat().iter().all(|c| !c.face_up));
    }
}

#[test]
fn openings_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let game = start(id, 6);
        let columns = piles(&game, Tableau);
        let heights: Vec<_> = columns.iter().map(Vec::len).collect();
        assert_eq!(heights, written.heights, "{id}");
        for column in &columns {
            let open = column.iter().filter(|card| card.face_up).count();
            assert_eq!(open, if written.hidden { 1 } else { column.len() }, "{id}");
            assert!(column.last().unwrap().face_up, "{id}");
        }
        if written.redeal == Redeal::RowsKingsDown {
            for column in faces(&columns) {
                assert!(column.windows(2).all(|p| is_king(&p[0]) || !is_king(&p[1])));
            }
        }
        assert_eq!(piles(&game, Foundation).len(), 4 * written.decks, "{id}");
        let homes = if written.aces_home {
            4 * written.decks
        } else {
            0
        };
        assert_eq!(held(&game, Foundation), homes, "{id}");
        assert_eq!(piles(&game, Cell).len(), written.cells, "{id}");
        assert_eq!(piles(&game, Reserve).len(), written.reserve, "{id}");
        assert_eq!(held(&game, Reserve), written.reserve, "{id}");
        let dealt = heights.iter().sum::<usize>() + homes + written.reserve;
        assert_eq!(held(&game, Stock), 52 * written.decks - dealt, "{id}");
    }
}

#[test]
fn moves_gaps_and_redeals_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let (mut redeals, mut fills) = (0, 0);
        for seed in 0..5_u64 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            let mut used = 0;
            for turn in 0..200_usize {
                written.check_moves(&game);
                let legal: Vec<_> = game
                    .legal_actions()
                    .into_iter()
                    .filter(|action| !matches!(action, Action::CompoundMove { .. }))
                    .collect();
                let may = match written.redeal {
                    Redeal::None => false,
                    Redeal::FoursFromTop | Redeal::FoursFromBottom => {
                        let old = faces(&piles(&game, Tableau));
                        written.after_redeal(&old).as_ref() != Some(&old)
                    }
                    _ => written.redeals.is_some_and(|limit| used < limit),
                };
                assert_eq!(
                    game.can_apply(Action::Redeal),
                    may && !game.is_won(),
                    "{id}"
                );
                if legal.is_empty() {
                    break;
                }
                let action = if may && turn % 9 == 8 {
                    Action::Redeal
                } else {
                    legal[(turn * 7 + seed as usize) % legal.len()]
                };
                let before = game.clone();
                game.apply(action).unwrap();
                save.actions.push(action);
                if action == Action::Redeal {
                    used += 1;
                    redeals += 1;
                    written.check_redeal(&before, &game);
                } else if let (Gap::Stock, Action::Move { from, .. }) = (written.gap, action) {
                    let stock = faces(&piles(&before, Stock)).concat();
                    if before.zone(from).len() == 1 && !stock.is_empty() {
                        let new: Vec<_> = game.zone(from).iter().map(|c| c.card).collect();
                        let expected: Vec<_> = stock.iter().rev().take(3).copied().collect();
                        assert_eq!(new, expected, "{id}");
                        fills += 1;
                    }
                }
                let after = game.clone();
                assert!(game.undo());
                assert_eq!(game.view(), before.view(), "{id}");
                game.apply(action).unwrap();
                assert_eq!(game.view(), after.view(), "{id}");
            }
            if let Some(limit) = written.redeals.filter(|&limit| limit == used) {
                assert_eq!(game.redeals_used(), limit, "{id}");
                assert_ne!(game.check(Action::Redeal), Ok(()), "{id}");
            }
            // A finished deal is not saved.
            if !game.is_won() {
                let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
                assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}");
            }
        }
        assert_eq!(redeals > 0, written.redeal != Redeal::None, "{id}");
        assert_eq!(fills > 0, written.gap == Gap::Stock, "{id}");
    }
}

#[test]
fn a_game_with_no_redeals_left_says_so() {
    let mut game = start("demon-fan", 2);
    for _ in 0..6 {
        game.apply(Action::Redeal).unwrap();
    }
    assert_eq!(game.check(Action::Redeal), Err(IllegalMove::NoRedeals));
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame, written: &Written) -> i64 {
    let columns = piles(game, Tableau);
    let ordered: i64 = columns
        .iter()
        .flat_map(|column| column.windows(2))
        .map(|pair| {
            if !pair[0].face_up {
                -6
            } else if written.build.holds(pair[1].card, pair[0].card) {
                3
            } else if pair[1].card.rank > pair[0].card.rank {
                -3
            } else {
                -1
            }
        })
        .sum();
    20 * held(game, Foundation) as i64 + ordered
        - 2 * held(game, Cell) as i64
        - i64::from(written.redeals.map_or(0, |_| 25 * game.redeals_used()))
}

/// A player that follows the most promising lines side by side.
fn wins(written: &Written, seed: u64, width: usize) -> bool {
    let mut seen = std::collections::HashSet::new();
    let mut lines = vec![start(written.id, seed)];
    for _ in 0..400 {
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
        if next.is_empty() {
            return false;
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

#[test]
fn every_game_can_be_won() {
    for written in games() {
        let seed = match written.id {
            "linus" => 3,
            "lucky-fan" | "intelligence" => 2,
            "phoenix" => 13,
            _ => 1,
        };
        assert!(wins(&written, seed, 20), "{} #{seed}", written.id);
    }
}
