//! The games of #926, checked against rules written out here rather than
//! against the specs.

use solgame_core::engine::{
    assist::hints, registry, save::SaveGame, Action, CardState, Game as _, IllegalMove, MaxRun,
    RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

#[derive(Clone, Copy)]
enum Build {
    Suit,
    SuitBothWays,
    AlternatingBothWaysRound,
    Alternating,
    Any,
}

impl Build {
    fn holds(self, upper: Card, lower: Card) -> bool {
        let (u, l) = (upper.rank.value(), lower.rank.value());
        let near = u + 1 == l || l + 1 == u;
        let suit = upper.suit == lower.suit;
        let colours = upper.suit.is_red() != lower.suit.is_red();
        match self {
            Self::Suit => u + 1 == l && suit,
            Self::SuitBothWays => near && suit,
            Self::AlternatingBothWaysRound => (near || u.abs_diff(l) == 12) && colours,
            Self::Alternating => u + 1 == l && colours,
            Self::Any => u + 1 == l,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Gap {
    Never,
    King,
    Any,
}

#[derive(Clone, Copy, PartialEq)]
enum Homes {
    Aces,
    Kings,
    /// The first card home sets the rank.
    Chosen,
    /// Half of them go up and half down, and cards pass between them.
    Both,
}

struct Written {
    id: &'static str,
    seed: u64,
    decks: usize,
    /// Cards of each column, unless the deal sends some of them home.
    heights: Vec<usize>,
    build: Build,
    /// Runs move whole.
    runs: bool,
    gap: Gap,
    homes: Homes,
    /// Cards that start at home.
    home: usize,
    redeals: u8,
    raise: bool,
}

fn games() -> Vec<Written> {
    use Build::{Alternating, AlternatingBothWaysRound, Any, Suit, SuitBothWays};
    let game = |id, seed, decks, heights, build, gap, home| Written {
        id,
        seed,
        decks,
        heights,
        build,
        runs: false,
        gap,
        homes: Homes::Aces,
        home,
        redeals: 0,
        raise: false,
    };
    let runs = |game| Written { runs: true, ..game };
    vec![
        Written {
            homes: Homes::Kings,
            redeals: 1,
            ..game("royal-family", 1, 1, vec![4; 12], SuitBothWays, Gap::Any, 4)
        },
        Written {
            redeals: 2,
            ..game(
                "indefatigable",
                1,
                1,
                vec![4; 12],
                SuitBothWays,
                Gap::Any,
                4,
            )
        },
        Written {
            homes: Homes::Both,
            redeals: 3,
            ..game(
                "rainbow-fan",
                2,
                2,
                vec![3; 20],
                SuitBothWays,
                Gap::Never,
                8,
            )
        },
        Written {
            raise: true,
            ..game("midnight-clover", 2, 1, vec![3; 16], Suit, Gap::King, 4)
        },
        runs(game("martha", 1, 1, vec![4; 12], Alternating, Gap::Any, 4)),
        runs(game("chateau", 2, 2, vec![8; 12], Any, Gap::King, 8)),
        Written {
            homes: Homes::Chosen,
            ..game(
                "castles-end",
                1,
                1,
                vec![5; 10],
                AlternatingBothWaysRound,
                Gap::Any,
                0,
            )
        },
        game(
            "napoleons-quadrilateral",
            14,
            2,
            vec![4; 12],
            Suit,
            Gap::King,
            8,
        ),
        runs(game("dieppe", 1, 2, vec![3; 8], Any, Gap::Any, 0)),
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

impl Written {
    fn goes_home(&self, game: &RuleGame, from: ZoneId, to: usize, card: Card) -> bool {
        let zones = game.spec().zones_of(Foundation);
        let homes = faces(&piles(game, Foundation));
        let suit = game.spec().zones[zones[to].index()].fixed_suit;
        let Some(&top) = homes[to].last() else {
            let base = match self.homes {
                Homes::Aces => Some(Rank::Ace),
                Homes::Kings => Some(Rank::King),
                Homes::Chosen => homes.iter().flatten().next().map(|first| first.rank),
                Homes::Both => Some(if to < 4 { Rank::Ace } else { Rank::King }),
            };
            return suit.is_none_or(|suit| suit == card.suit)
                && base.is_none_or(|base| base == card.rank)
                && !zones.contains(&from);
        };
        let up = match self.homes {
            Homes::Kings => false,
            Homes::Both => to < 4,
            _ => true,
        };
        let (below, above) = if up { (top, card) } else { (card, top) };
        let next = below.rank.value() % 13 + 1 == above.rank.value();
        let round = above.rank == Rank::Ace;
        top.suit == card.suit
            && next
            && (!round || self.homes == Homes::Chosen)
            && homes[to].len() < 13
    }

    fn check_moves(&self, game: &RuleGame) {
        let spec = game.spec();
        let homes = spec.zones_of(Foundation);
        for (from, zone) in spec.zones.iter().enumerate() {
            let from = ZoneId(from as u16);
            let source = game.zone(from);
            for count in 1..=source.len() {
                let run = &source[source.len() - count..];
                let lead = run[0].card;
                let ordered = run
                    .windows(2)
                    .all(|pair| self.build.holds(pair[1].card, pair[0].card));
                let movable = run.iter().all(|card| card.face_up)
                    && (count == 1 || self.runs && ordered && zone.role == Tableau);
                for (to, destination) in spec.zones.iter().enumerate() {
                    let to = ZoneId(to as u16);
                    let leaves = match zone.role {
                        Tableau | Waste | Reserve => true,
                        // Between two homes, but the first card of each stays.
                        Foundation => self.homes == Homes::Both && destination.role == Foundation,
                        _ => false,
                    };
                    let fits = match (destination.role, game.zone(to).last()) {
                        (Tableau, Some(top)) => self.build.holds(lead, top.card),
                        (Tableau, None) => match self.gap {
                            Gap::Never => false,
                            Gap::King => lead.rank == Rank::King,
                            Gap::Any => count == 1 || self.id != "martha",
                        },
                        (Foundation, _) => {
                            let to = homes.iter().position(|&home| home == to).unwrap();
                            count == 1 && self.goes_home(game, from, to, lead)
                        }
                        _ => false,
                    };
                    let action = Action::Move {
                        from,
                        count: count as u8,
                        to,
                    };
                    assert_eq!(
                        game.can_apply(action),
                        from != to && leaves && movable && fits && !game.is_won(),
                        "{}: {action:?}",
                        self.id
                    );
                }
            }
        }
    }

    fn check_raises(&self, game: &RuleGame, used: bool) {
        let columns = game.spec().zones_of(Tableau);
        for &from in &columns {
            for index in 0..game.zone(from).len() {
                for &to in &columns {
                    let index = index as u16;
                    let covered = usize::from(index) + 1 < game.zone(from).len();
                    assert_eq!(
                        game.can_apply(Action::ExtractBuried { from, index, to }),
                        self.raise && !used && from == to && covered && !game.is_won(),
                        "{}",
                        self.id
                    );
                }
            }
        }
    }

    fn check_redeal(&self, before: &RuleGame, after: &RuleGame) {
        let old = faces(&piles(before, Tableau));
        let expected: Vec<Vec<Card>> = if self.id == "rainbow-fan" {
            let turned = |column: &Vec<Card>| match column.split_last() {
                Some((&top, rest)) => [&[top], rest].concat(),
                None => Vec::new(),
            };
            old.iter().map(turned).collect()
        } else {
            let mut columns = vec![Vec::new(); 12];
            for (i, card) in old.concat().into_iter().enumerate() {
                columns[i % 12].push(card);
            }
            columns
        };
        assert_eq!(faces(&piles(after, Tableau)), expected, "{}", self.id);
        assert_eq!(piles(before, Stock), piles(after, Stock), "{}", self.id);
    }
}

#[test]
fn openings_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        for seed in 0..20 {
            let game = start(id, seed);
            let columns = piles(&game, Tableau);
            let homes = held(&game, Foundation);
            let heights: Vec<_> = columns.iter().map(Vec::len).collect();
            let on_columns: usize = heights.iter().sum();
            match id {
                "napoleons-quadrilateral" => {
                    let full: usize = written.heights.iter().sum();
                    assert_eq!(on_columns + homes - written.home, full);
                    assert!(heights.iter().all(|&height| height <= 4));
                }
                "dieppe" => {
                    assert_eq!(heights, written.heights);
                    // Nothing that fits is left lying.
                    let zones = game.spec().zones_of(Tableau);
                    for (&zone, column) in zones.iter().zip(&columns) {
                        let card = column.last().unwrap().card;
                        assert!((0..8).all(|home| !written.goes_home(&game, zone, home, card)));
                    }
                }
                _ => {
                    assert_eq!(heights, written.heights, "{id}");
                    assert_eq!(homes, written.home, "{id}");
                }
            }
            for column in &columns {
                for (row, card) in column.iter().enumerate() {
                    assert_eq!(card.face_up, id != "martha" || row % 2 == 1, "{id}");
                }
            }
            let reserve = if id == "castles-end" { 2 } else { 0 };
            assert_eq!(held(&game, Reserve), reserve, "{id}");
            let left = 52 * written.decks - on_columns - homes - reserve;
            assert_eq!(held(&game, Stock), left, "{id}");
        }
    }
}

/// The deal of Napoleon's Quadrilateral, followed card by card.
#[test]
fn fitting_cards_go_home_while_the_square_is_dealt() {
    let mut early = 0;
    for seed in 0..50 {
        let game = start("napoleons-quadrilateral", seed);
        let homes = faces(&piles(&game, Foundation));
        let columns = faces(&piles(&game, Tableau));
        early += homes.concat().len() - 8;
        // A two in a column was dealt while both Aces of its suit were covered.
        for two in columns.concat().iter().filter(|c| c.rank == Rank::Two) {
            let covered = homes
                .iter()
                .filter(|home| home[0].suit == two.suit)
                .all(|home| home.len() > 1);
            assert!(covered, "{seed}: {two:?}");
        }
    }
    assert!(early > 50, "{early}");
}

#[test]
fn moves_and_redeals_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let (mut redeals, mut raises, mut fills) = (0, 0, 0);
        for seed in 0..6_u64 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            let (mut used, mut raised) = (0, false);
            for turn in 0..200_usize {
                written.check_moves(&game);
                written.check_raises(&game, raised);
                let may = used < written.redeals && !game.is_won();
                assert_eq!(game.can_apply(Action::Redeal), may, "{id}");
                let legal: Vec<_> = game
                    .legal_actions()
                    .into_iter()
                    .filter(|action| !matches!(action, Action::CompoundMove { .. }))
                    .collect();
                if legal.is_empty() {
                    break;
                }
                let action = if may && turn % 30 == 29 {
                    Action::Redeal
                } else {
                    legal[(turn * 7 + seed as usize) % legal.len()]
                };
                let before = game.clone();
                game.apply(action).unwrap();
                save.actions.push(action);
                match action {
                    Action::Redeal => {
                        used += 1;
                        redeals += 1;
                        written.check_redeal(&before, &game);
                    }
                    Action::ExtractBuried { from, index, .. } => {
                        raised = true;
                        raises += 1;
                        let mut expected = before.zone(from).to_vec();
                        let card = expected.remove(index.into());
                        expected.push(card);
                        assert_eq!(game.zone(from), expected, "{id}");
                    }
                    Action::Move { from, .. } if id == "rainbow-fan" => {
                        let stock = faces(&piles(&before, Stock)).concat();
                        let role = game.spec().zones[from.index()].role;
                        if role == Tableau && before.zone(from).len() == 1 && !stock.is_empty() {
                            let new: Vec<_> = game.zone(from).iter().map(|c| c.card).collect();
                            let next: Vec<_> = stock.iter().rev().take(3).copied().collect();
                            assert_eq!(new, next);
                            fills += 1;
                        }
                    }
                    _ => {}
                }
                let after = game.clone();
                assert!(game.undo());
                assert_eq!(game.view(), before.view(), "{id}");
                game.apply(action).unwrap();
                assert_eq!(game.view(), after.view(), "{id}");
            }
            // A finished deal is not saved.
            if !game.is_won() {
                let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
                assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}");
            }
        }
        assert_eq!(redeals > 0, written.redeals > 0, "{id}");
        assert_eq!(raises > 0, written.raise, "{id}");
        assert_eq!(fills > 0, id == "rainbow-fan", "{id}");
    }
}

#[test]
fn turns_run_out() {
    let mut game = start("rainbow-fan", 2);
    for _ in 0..3 {
        game.apply(Action::Redeal).unwrap();
    }
    assert_eq!(game.check(Action::Redeal), Err(IllegalMove::NoRedeals));
}

/// The one raise is not wasted: a card that can go home comes first.
#[test]
fn a_hint_raises_the_most_useful_card() {
    let mut useful = 0;
    for seed in 0..60 {
        let game = start("midnight-clover", seed);
        let goes_home = |action: &Action| {
            let mut raised = game.clone();
            let Action::ExtractBuried { from, .. } = *action else {
                return false;
            };
            raised.apply(*action).unwrap();
            let homes = raised.spec().zones_of(Foundation);
            let mut homes = homes.into_iter();
            homes.any(|to| raised.can_apply(Action::Move { from, count: 1, to }))
        };
        let raises = |action: &&Action| matches!(action, Action::ExtractBuried { .. });
        let hints = hints(&game);
        if hints.iter().any(goes_home) {
            useful += 1;
            assert!(goes_home(hints.iter().find(raises).unwrap()), "{seed}");
        }
    }
    assert!(useful > 10);
}

/// Martha with the player's own rule that only Kings fill a gap.
#[test]
fn a_whole_run_fills_a_gap_when_only_kings_may() {
    let entry = registry::lookup_str("martha--ek").unwrap();
    let rules = entry.metadata().rules;
    assert!(rules
        .moves
        .iter()
        .any(|line| line.contains("run headed by a King")));
    let rule = entry.spec().rules.iter();
    assert!(rule
        .filter(|rule| (rule.from, rule.to) == (Tableau, Tableau))
        .all(|rule| rule.max_run == MaxRun::Unlimited));
}

/// The player's own rules say which runs move, and never take the raise away.
#[test]
fn own_rules_fit_runs_and_raises() {
    let mixed = registry::lookup_str("martha--bn").unwrap();
    let moves = mixed.metadata().rules.moves;
    let built = |line: &&&str| line.starts_with("Build columns");
    assert_eq!(moves.iter().filter(built).count(), 1, "{moves:?}");
    let run = "between columns only as an ordered run in alternating colours";
    assert!(moves.iter().any(|line| line.contains(run)), "{moves:?}");
    assert!(registry::lookup_str("midnight-clover--mr").is_none());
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
    let raised = written.raise && !game.remaining_buried_draw();
    if game.spec().stock.is_some() {
        // Drawing gains a little, so that no line only moves cards about.
        return 12 * held(game, Foundation) as i64 + 3 * ordered
            - 2 * held(game, Waste) as i64
            - 4 * held(game, Stock) as i64;
    }
    20 * held(game, Foundation) as i64 + ordered
        - 2 * held(game, Waste) as i64
        - 25 * i64::from(game.redeals_used())
        - 25 * i64::from(raised)
}

/// A player that follows the most promising lines side by side.
fn wins(written: &Written, seed: u64, width: usize) -> bool {
    let mut seen = HashSet::new();
    let mut lines = vec![start(written.id, seed)];
    for _ in 0..500 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                game.apply(action).unwrap();
                if game.is_won() {
                    return true;
                }
                // Columns in another order are the same position.
                let mut columns = faces(&piles(game, Tableau));
                columns.sort_by_key(|column| {
                    let code = |card: &Card| u64::from(card.rank.value()) * 4 + card.suit as u64;
                    column.iter().map(code).collect::<Vec<_>>()
                });
                let mut hash = std::hash::DefaultHasher::new();
                (game.redeals_used(), game.remaining_buried_draw()).hash(&mut hash);
                columns.hash(&mut hash);
                for role in [Waste, Reserve, Foundation] {
                    faces(&piles(game, role)).hash(&mut hash);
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
        assert!(wins(&written, written.seed, 40), "{}", written.id);
    }
}
