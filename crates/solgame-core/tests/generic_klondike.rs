//! The Klondike specs: the pinned seed-5 replay, refusals, the view, finishing
//! and scoring.
use solgame_core::engine::{
    assist::finish_plan, klondike::klondike, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};

fn zone(g: &RuleGame, role: ZoneRole, index: usize) -> ZoneId {
    g.spec().zones_of(role)[index]
}

/// A step of the replay notation: D = draw, W = waste, 1..7 = tableau,
/// 4.2 = start at the second card of column four, C/D/H/S = foundation.
fn parse(g: &RuleGame, token: &str) -> Action {
    if token == "D" {
        return Action::Draw;
    }
    let (src, dst) = token.split_once('>').unwrap();
    let (from, count) = if src == "W" {
        (zone(g, ZoneRole::Waste, 0), 1)
    } else {
        let (column, row) = src
            .split_once('.')
            .map_or((src, None), |(c, r)| (c, Some(r)));
        let from = zone(g, ZoneRole::Tableau, column.parse::<usize>().unwrap() - 1);
        let count = row.map_or(1, |r| g.zone(from).len() - r.parse::<usize>().unwrap() + 1);
        (from, count as u8)
    };
    let to = match ["C", "D", "H", "S"].iter().position(|&s| s == dst) {
        Some(suit) => zone(g, ZoneRole::Foundation, suit),
        None => zone(g, ZoneRole::Tableau, dst.parse::<usize>().unwrap() - 1),
    };
    Action::Move { from, count, to }
}

fn seed_five() -> RuleGame {
    RuleGame::new(klondike(1), 5).unwrap()
}

#[test]
fn spec_ids_and_revisions_are_stable() {
    assert_eq!(klondike(1).id.as_str(), "klondike-draw1");
    assert_eq!(klondike(3).id.as_str(), "klondike-draw3");
    let id = klondike(3).deal_id(7);
    assert_eq!((id.rules_revision, id.shuffle_revision, id.seed), (1, 1, 7));
}

#[test]
fn seed_five_replay_wins_and_rewinds() {
    let mut game = seed_five();
    let initial = game.clone();
    for token in include_str!("fixtures/seed-5.replay").split_whitespace() {
        let action = parse(&game, token);
        assert!(game.can_apply(action), "{token}");
        game.apply(action).unwrap();
    }
    assert_eq!(game.outcome(), Outcome::Won);
    assert_eq!(game.move_count(), 127);
    while game.undo() {}
    assert_eq!(game, initial);
}

#[test]
fn illegal_actions_change_nothing() {
    let mut generic = RuleGame::new(klondike(1), 9).unwrap();
    let tableau = [0, 1].map(|i| zone(&generic, ZoneRole::Tableau, i));
    let stock = zone(&generic, ZoneRole::Stock, 0);
    let waste = zone(&generic, ZoneRole::Waste, 0);
    let before = generic.clone();
    for bad in [
        Action::Move {
            from: tableau[0],
            count: 0,
            to: tableau[1],
        },
        Action::Move {
            from: tableau[0],
            count: 9,
            to: tableau[1],
        },
        Action::Move {
            from: tableau[0],
            count: 1,
            to: tableau[0],
        },
        Action::Move {
            from: stock,
            count: 1,
            to: waste,
        },
        Action::Move {
            from: ZoneId(99),
            count: 1,
            to: waste,
        },
    ] {
        assert!(generic.apply(bad).is_err(), "{bad:?}");
        assert_eq!(generic, before);
    }
    assert!(!generic.undo());
}

#[test]
fn view_exposes_zones_without_rule_logic() {
    let generic = seed_five();
    let view = generic.view();
    assert_eq!(view.zones.len(), 13);
    let total: usize = view.zones.iter().map(|z| z.cards.len()).sum();
    assert_eq!(total, 52);
    assert_eq!(view.zones[0].name, "stock");
}

#[test]
fn the_winning_replay_becomes_finishable() {
    let mut game = seed_five();
    let mut finish_seen = 0;
    for token in include_str!("fixtures/seed-5.replay").split_whitespace() {
        game.apply(parse(&game, token)).unwrap();
        if let Some(plan) = finish_plan(&game) {
            let mut sim = game.clone();
            for action in plan {
                sim.apply(action).unwrap();
            }
            assert_eq!(sim.outcome(), Outcome::Won, "after {token}");
            finish_seen += 1;
        }
    }
    assert!(finish_seen > 0, "the replay should become finishable");
}

#[test]
fn seed_five_scores_standard_without_affecting_the_rules() {
    use solgame_core::scoring::{Mode, Score};
    use std::time::Duration;

    let mut generic = seed_five();
    let initial_standard = Score::start(generic.spec(), Mode::Standard).unwrap();
    let mut scores = vec![initial_standard];
    let mut replay = Vec::new();
    for token in include_str!("fixtures/seed-5.replay").split_whitespace() {
        let action = parse(&generic, token);
        let events = generic.apply(action).unwrap();
        scores.push(
            scores
                .last()
                .unwrap()
                .after(generic.spec(), &events)
                .unwrap(),
        );
        assert_eq!(generic.move_count() + 1, scores.len());
        replay.push(action);
    }
    assert_eq!(generic.outcome(), Outcome::Won);
    let &standard = scores.last().unwrap();
    // 52 foundation cards, 21 tableau reveals, 13 waste→tableau moves,
    // two stock recycles (with enough points to absorb their full penalty).
    assert_eq!(standard.points(Duration::ZERO), 490);
    assert_eq!(standard.points(Duration::from_secs(25)), 486);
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
    assert_eq!(scores[cursor], initial_standard);
    while generic.redo() {
        cursor += 1;
    }
    assert_eq!(scores[cursor], standard);
    assert_eq!(generic.outcome(), Outcome::Won);
}
