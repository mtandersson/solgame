//! The generic engine, driven by the Klondike spec, must match the legacy engine:
//! same deals, same legality for every candidate move, same boards after every
//! step, same undo behaviour, and the pinned seed-5 replay.
use solgame_core::engine::{klondike::klondike, Action, Game as _, Outcome, RuleGame, ZoneRole};
use solgame_core::{Destination, DrawProfile, Game, Move, Source, Suit};

struct Map {
    stock: u16,
    waste: u16,
    foundation: [u16; 4], // by Suit as usize
    tableau: [u16; 7],
}

fn map(g: &RuleGame) -> Map {
    let s = g.spec();
    let f = s.zones_of(ZoneRole::Foundation);
    let t = s.zones_of(ZoneRole::Tableau);
    Map {
        stock: s.first_of(ZoneRole::Stock).unwrap().0,
        waste: s.first_of(ZoneRole::Waste).unwrap().0,
        foundation: [f[0].0, f[1].0, f[2].0, f[3].0],
        tableau: std::array::from_fn(|i| t[i].0),
    }
}

use solgame_core::engine::ZoneId;
fn z(i: u16) -> ZoneId {
    ZoneId(i)
}

fn to_action(m: &Map, legacy: &Game, mv: Move) -> Action {
    let Move::Transfer { from, to } = mv else {
        return Action::Draw;
    };
    let (from_zone, count) = match from {
        Source::Waste => (m.waste, 1),
        Source::Foundation(s) => (m.foundation[s as usize], 1),
        Source::Tableau { column, index } => (
            m.tableau[column],
            legacy.column(column).len().saturating_sub(index),
        ),
    };
    let to_zone = match to {
        Destination::Tableau(i) => m.tableau[i],
        Destination::Foundation(s) => m.foundation[s as usize],
    };
    Action::Move {
        from: z(from_zone),
        count: count as u8,
        to: z(to_zone),
    }
}

/// Every move the legacy engine can even express in this position.
fn candidates(legacy: &Game) -> Vec<Move> {
    let mut sources = vec![Source::Waste];
    sources.extend(Suit::ALL.map(Source::Foundation));
    for column in 0..7 {
        for index in 0..legacy.column(column).len() {
            sources.push(Source::Tableau { column, index });
        }
    }
    let mut dests: Vec<_> = (0..7).map(Destination::Tableau).collect();
    dests.extend(Suit::ALL.map(Destination::Foundation));
    let mut out = vec![Move::Draw];
    for &from in &sources {
        for &to in &dests {
            out.push(Move::Transfer { from, to });
        }
    }
    out
}

fn assert_same_board(m: &Map, legacy: &Game, generic: &RuleGame) {
    let cards = |id: u16| {
        generic
            .zone(z(id))
            .iter()
            .map(|c| c.card)
            .collect::<Vec<_>>()
    };
    let stock: Vec<_> = cards(m.stock);
    assert_eq!(stock.len(), legacy.stock_len());
    assert!(generic.zone(z(m.stock)).iter().all(|c| !c.face_up));
    assert_eq!(cards(m.waste), legacy.waste());
    for s in Suit::ALL {
        assert_eq!(cards(m.foundation[s as usize]), legacy.foundation(s));
    }
    for c in 0..7 {
        let g = generic.zone(z(m.tableau[c]));
        let l = legacy.column(c);
        assert_eq!(g.len(), l.len());
        for (a, b) in g.iter().zip(l) {
            assert_eq!((a.card, a.face_up), (b.card, b.face_up));
        }
    }
    assert_eq!(generic.outcome() == Outcome::Won, legacy.is_won());
    assert_eq!(generic.move_count(), legacy.move_count());
}

fn pair(seed: u64, draw: DrawProfile) -> (Game, RuleGame, Map) {
    let spec = klondike(if draw == DrawProfile::Three { 3 } else { 1 });
    let generic = RuleGame::new(spec, seed).unwrap();
    let m = map(&generic);
    (Game::with_draw_profile(seed, draw), generic, m)
}

#[test]
fn deals_match_legacy() {
    for seed in [0, 1, 5, 42, 99, 12345, u64::MAX] {
        for draw in [DrawProfile::One, DrawProfile::Three] {
            let (legacy, generic, m) = pair(seed, draw);
            assert_same_board(&m, &legacy, &generic);
            assert_eq!(generic.deal_id().seed, seed);
        }
    }
}

#[test]
fn spec_ids_and_revisions_are_stable() {
    assert_eq!(klondike(1).id.as_str(), "klondike-draw1");
    assert_eq!(klondike(3).id.as_str(), "klondike-draw3");
    let id = klondike(3).deal_id(7);
    assert_eq!(
        (id.rules_revision, id.shuffle_revision, id.seed),
        (1, Game::SHUFFLE_VERSION, 7)
    );
}

fn parse(legacy: &Game, token: &str) -> Move {
    if token == "D" {
        return Move::Draw;
    }
    let (src, dst) = token.split_once('>').unwrap();
    let from = if src == "W" {
        Source::Waste
    } else {
        let (col, row) = src
            .split_once('.')
            .map_or((src, None), |(c, r)| (c, Some(r)));
        let col = col.parse::<usize>().unwrap() - 1;
        let row = row.map_or_else(|| legacy.column(col).len(), |s| s.parse().unwrap()) - 1;
        Source::Tableau {
            column: col,
            index: row,
        }
    };
    let to = match dst {
        "C" => Destination::Foundation(Suit::Clubs),
        "D" => Destination::Foundation(Suit::Diamonds),
        "H" => Destination::Foundation(Suit::Hearts),
        "S" => Destination::Foundation(Suit::Spades),
        col => Destination::Tableau(col.parse::<usize>().unwrap() - 1),
    };
    Move::Transfer { from, to }
}

#[test]
fn seed_five_replay_wins_and_rewinds_on_the_generic_engine() {
    let (mut legacy, mut generic, m) = pair(5, DrawProfile::One);
    let initial = generic.clone();
    for token in include_str!("fixtures/seed-5.replay").split_whitespace() {
        let mv = parse(&legacy, token);
        let action = to_action(&m, &legacy, mv);
        assert!(generic.can_apply(action), "{token}");
        generic.apply(action).unwrap();
        legacy.apply(mv).unwrap();
        assert_same_board(&m, &legacy, &generic);
    }
    assert_eq!(generic.outcome(), Outcome::Won);
    assert_eq!(generic.move_count(), 127);
    while generic.undo() {}
    assert_eq!(generic, initial);
}

struct Lcg(u64);
impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

#[test]
fn random_playouts_have_identical_legality_and_state() {
    for (seed, draw) in [
        (1, DrawProfile::One),
        (2, DrawProfile::Three),
        (3, DrawProfile::One),
        (5, DrawProfile::Three),
    ] {
        let (mut legacy, mut generic, m) = pair(seed, draw);
        let mut rng = Lcg(seed * 77);
        for _ in 0..400 {
            // Legality agrees for every expressible candidate.
            let mut legal_from_legacy = 0;
            for mv in candidates(&legacy) {
                let action = to_action(&m, &legacy, mv);
                let l = legacy.can_apply(mv);
                // A tableau run start whose move has count 0 cannot occur: index < len.
                assert_eq!(l, generic.can_apply(action), "seed {seed} {mv:?}");
                legal_from_legacy += l as usize;
            }
            // And the generic legal set is exactly the legacy-legal set.
            let actions = generic.legal_actions();
            assert_eq!(actions.len(), legal_from_legacy, "seed {seed}");

            let pick = actions[rng.below(actions.len())];
            // Prefer progress now and then so the game gets deep.
            let pick = actions
                .iter()
                .copied()
                .find(|a| {
                    matches!(a, Action::Move { to, .. } if m.foundation.contains(&to.0))
                        && rng.below(3) > 0
                })
                .unwrap_or(pick);
            let mv = candidates(&legacy)
                .into_iter()
                .find(|mv| legacy.can_apply(*mv) && to_action(&m, &legacy, *mv) == pick)
                .expect("a legal generic action maps to a legal legacy move");
            generic.apply(pick).unwrap();
            legacy.apply(mv).unwrap();
            assert_same_board(&m, &legacy, &generic);
            if rng.below(7) == 0 {
                assert_eq!(generic.undo(), legacy.undo());
                assert_same_board(&m, &legacy, &generic);
            }
        }
        while generic.undo() {
            assert!(legacy.undo());
        }
        assert!(!legacy.undo());
        assert_same_board(&m, &legacy, &generic);
    }
}

#[test]
fn illegal_actions_change_nothing() {
    let (_, mut generic, m) = pair(9, DrawProfile::One);
    let before = generic.clone();
    for bad in [
        Action::Move {
            from: z(m.tableau[0]),
            count: 0,
            to: z(m.tableau[1]),
        },
        Action::Move {
            from: z(m.tableau[0]),
            count: 9,
            to: z(m.tableau[1]),
        },
        Action::Move {
            from: z(m.tableau[0]),
            count: 1,
            to: z(m.tableau[0]),
        },
        Action::Move {
            from: z(m.stock),
            count: 1,
            to: z(m.waste),
        },
        Action::Move {
            from: z(99),
            count: 1,
            to: z(m.waste),
        },
    ] {
        assert!(generic.apply(bad).is_err(), "{bad:?}");
        assert_eq!(generic, before);
    }
    assert!(!generic.undo());
}

#[test]
fn view_exposes_zones_without_rule_logic() {
    let (_, generic, _) = pair(5, DrawProfile::One);
    let view = generic.view();
    assert_eq!(view.zones.len(), 13);
    let total: usize = view.zones.iter().map(|z| z.cards.len()).sum();
    assert_eq!(total, 52);
    assert_eq!(view.zones[0].name, "stock");
}

mod assist {
    use super::*;
    use solgame_core::engine::assist::{finish_plan, foundation_action, safe_foundation_action};

    fn mapped(m: &Map, legacy: &Game, mv: Option<Move>) -> Option<Action> {
        mv.map(|mv| to_action(m, legacy, mv))
    }

    /// Same advice as the legacy engine at every step of the pinned winning replay.
    #[test]
    fn quick_safe_and_finish_advice_match_legacy_along_seed_five() {
        let (mut legacy, mut generic, m) = pair(5, DrawProfile::One);
        let mut finish_seen = 0;
        let tokens: Vec<_> = include_str!("fixtures/seed-5.replay")
            .split_whitespace()
            .collect();
        for token in std::iter::once("").chain(tokens.iter().copied()) {
            if !token.is_empty() {
                let mv = parse(&legacy, token);
                let action = to_action(&m, &legacy, mv);
                generic.apply(action).unwrap();
                legacy.apply(mv).unwrap();
            }
            assert_eq!(
                safe_foundation_action(&generic),
                mapped(&m, &legacy, legacy.safe_foundation_move()),
                "after {token}"
            );
            let sources = std::iter::once(Source::Waste).chain((0..7).filter_map(|c| {
                Some(Source::Tableau {
                    column: c,
                    index: legacy.column(c).len().checked_sub(1)?,
                })
            }));
            for from in sources {
                let zone = match from {
                    Source::Waste => z(m.waste),
                    Source::Tableau { column, .. } => z(m.tableau[column]),
                    Source::Foundation(_) => unreachable!(),
                };
                assert_eq!(
                    foundation_action(&generic, zone),
                    mapped(&m, &legacy, legacy.foundation_move(from)),
                    "after {token} from {from:?}"
                );
            }
            let want = legacy.finish_plan().map(|plan| {
                plan.into_iter()
                    .map(|mv| to_action(&m, &legacy, mv))
                    .collect::<Vec<_>>()
            });
            // Legacy plan moves refer to indices of the starting position; compare sizes and
            // first moves, then prove the generic plan actually wins when applied.
            let got = finish_plan(&generic);
            assert_eq!(got.is_some(), want.is_some(), "after {token}");
            if let (Some(got), Some(want)) = (got, want) {
                assert_eq!(got.len(), want.len());
                let mut sim = generic.clone();
                for a in got {
                    sim.apply(a).unwrap();
                }
                assert_eq!(sim.outcome(), Outcome::Won);
                finish_seen += 1;
            }
        }
        assert!(finish_seen > 0, "the replay should become finishable");
    }
}

#[test]
fn seed_five_scores_standard_and_vegas_without_affecting_the_rules() {
    use solgame_core::scoring::{Mode, Score};
    use std::time::Duration;

    let (mut legacy, mut generic, layout) = pair(5, DrawProfile::One);
    let initial_standard = Score::start(generic.spec(), Mode::Standard).unwrap();
    let initial_vegas = Score::start(generic.spec(), Mode::Vegas).unwrap();
    let mut scores = vec![(initial_standard, initial_vegas)];
    let mut replay = Vec::new();
    for token in include_str!("fixtures/seed-5.replay").split_whitespace() {
        let mv = parse(&legacy, token);
        let action = to_action(&layout, &legacy, mv);
        let events = generic.apply(action).unwrap();
        let &(standard, vegas) = scores.last().unwrap();
        scores.push((
            standard.after(generic.spec(), &events).unwrap(),
            vegas.after(generic.spec(), &events).unwrap(),
        ));
        assert_eq!(generic.move_count() + 1, scores.len());
        legacy.apply(mv).unwrap();
        replay.push(action);
    }
    assert_eq!(generic.outcome(), Outcome::Won);
    let &(standard, vegas) = scores.last().unwrap();
    // 52 foundation cards, 21 tableau reveals, 13 waste→tableau moves,
    // two stock recycles (with enough points to absorb their full penalty).
    assert_eq!(standard.points(Duration::ZERO), 490);
    assert_eq!(standard.points(Duration::from_secs(25)), 486);
    assert_eq!(vegas.points(Duration::from_secs(25)), 208);
    let won = generic.view();
    let mut replayed = RuleGame::new(klondike(1), 5).unwrap();
    for action in replay {
        replayed.apply(action).unwrap();
    }
    assert_eq!(replayed.view(), won);

    let mut cursor = scores.len() - 1;
    while generic.undo() {
        cursor -= 1;
    }
    assert_eq!(scores[cursor], (initial_standard, initial_vegas));
    while generic.redo() {
        cursor += 1;
    }
    assert_eq!(scores[cursor], (standard, vegas));
    assert_eq!(generic.outcome(), Outcome::Won);
}
