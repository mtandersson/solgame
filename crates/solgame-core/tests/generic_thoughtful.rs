use std::collections::HashSet;

use solgame_core::engine::{
    klondike::{klondike, thoughtful, whitehead, THOUGHTFUL, WHITEHEAD},
    Action, Game as _, Outcome, Redeals, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{DrawProfile, Suit};

fn zone(g: &RuleGame, role: ZoneRole, index: usize) -> ZoneId {
    g.spec().zones_of(role)[index]
}

/// A recorded step: a transfer, or `None` to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    Waste,
    Foundation(Suit),
    /// A face-up sequence, starting at its bottom card.
    Tableau {
        column: usize,
        index: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Destination {
    Tableau(usize),
    Foundation(Suit),
}

type Step = Option<(Source, Destination)>;

fn to_generic(g: &RuleGame, step: Step) -> Action {
    let Some((from, to)) = step else {
        return Action::Draw;
    };
    let (from, count) = match from {
        Source::Waste => (zone(g, ZoneRole::Waste, 0), 1),
        Source::Foundation(suit) => (zone(g, ZoneRole::Foundation, suit as usize), 1),
        Source::Tableau { column, index } => {
            let from = zone(g, ZoneRole::Tableau, column);
            (from, g.zone(from).len().saturating_sub(index) as u8)
        }
    };
    let to = match to {
        Destination::Tableau(column) => zone(g, ZoneRole::Tableau, column),
        Destination::Foundation(suit) => zone(g, ZoneRole::Foundation, suit as usize),
    };
    Action::Move { from, to, count }
}

fn assert_conserved(g: &RuleGame) {
    let view = g.view();
    let mut instances = HashSet::new();
    let mut faces = HashSet::new();
    for state in view.zones.iter().flat_map(|zone| zone.cards) {
        assert!(instances.insert(state.instance));
        assert!(faces.insert(state.card));
    }
    assert_eq!(instances.len(), 52);
}

#[test]
fn seed_five_pins_the_open_tableau_and_hidden_stock() {
    let g = RuleGame::new(thoughtful(DrawProfile::Three, Redeals::Unlimited), 5).unwrap();
    assert_eq!(g.spec().id.as_str(), THOUGHTFUL);
    let mut fixture = include_str!("fixtures/thoughtful-seed-5.instances")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|word| word.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
        });
    let closed = RuleGame::new(klondike(3), 5).unwrap();
    for column in 0..7 {
        let cards = g.zone(zone(&g, ZoneRole::Tableau, column));
        assert_eq!(cards.len(), column + 1);
        assert_eq!(
            cards.iter().map(|c| c.instance.0).collect::<Vec<_>>(),
            fixture.next().unwrap()
        );
        let other = closed.zone(zone(&closed, ZoneRole::Tableau, column));
        assert!(cards
            .iter()
            .map(|c| c.card)
            .eq(other.iter().map(|c| c.card)));
        assert!(cards.iter().all(|c| c.face_up));
        assert_eq!(other.iter().filter(|c| c.face_up).count(), 1);
    }
    let stock = g.zone(zone(&g, ZoneRole::Stock, 0));
    assert_eq!(stock.len(), 24);
    assert!(stock.iter().all(|c| !c.face_up));
    assert_eq!(
        stock.iter().rev().map(|c| c.instance.0).collect::<Vec<_>>(),
        fixture.next().unwrap()
    );
    assert!(fixture.next().is_none());
}

#[test]
fn known_draw_one_win_replays_and_rewinds_with_all_cards_visible() {
    let mut game = RuleGame::new(thoughtful(DrawProfile::One, Redeals::Unlimited), 5).unwrap();
    let initial = game.clone();
    for token in include_str!("fixtures/seed-5.replay").split_whitespace() {
        let mv = if token == "D" {
            Action::Draw
        } else {
            let (src, dst) = token.split_once('>').unwrap();
            let (from, count) = if src == "W" {
                (zone(&game, ZoneRole::Waste, 0), 1)
            } else {
                let (column, row) = src
                    .split_once('.')
                    .map_or((src, None), |(c, r)| (c, Some(r)));
                let from = zone(
                    &game,
                    ZoneRole::Tableau,
                    column.parse::<usize>().unwrap() - 1,
                );
                (
                    from,
                    row.map_or(1, |r| {
                        game.zone(from).len() - r.parse::<usize>().unwrap() + 1
                    }) as u8,
                )
            };
            let to = if let Some(suit) = ["C", "D", "H", "S"].iter().position(|&s| s == dst) {
                zone(&game, ZoneRole::Foundation, suit)
            } else {
                zone(&game, ZoneRole::Tableau, dst.parse::<usize>().unwrap() - 1)
            };
            Action::Move { from, count, to }
        };
        game.apply(mv)
            .unwrap_or_else(|error| panic!("{token}: {error}"));
        assert_conserved(&game);
    }
    assert_eq!(game.outcome(), Outcome::Won);
    assert_eq!(game.move_count(), 127);
    while game.undo() {
        assert_conserved(&game);
    }
    assert_eq!(game, initial);
}

#[test]
fn draw_count_and_redeal_limit_are_independent_parameters() {
    let mut one = RuleGame::new(thoughtful(DrawProfile::One, Redeals::Limited(1)), 5).unwrap();
    let mut three = RuleGame::new(thoughtful(DrawProfile::Three, Redeals::Unlimited), 5).unwrap();
    assert_ne!(one.spec().id, three.spec().id);
    for _ in 0..24 {
        one.apply(Action::Draw).unwrap();
    }
    assert_eq!(one.zone(zone(&one, ZoneRole::Waste, 0)).len(), 24);
    one.apply(Action::Draw).unwrap();
    assert_eq!(one.redeals_used(), 1);
    for _ in 0..24 {
        one.apply(Action::Draw).unwrap();
    }
    assert!(!one.can_apply(Action::Draw));
    assert!(one.undo());
    assert!(one.can_apply(Action::Draw));

    three.apply(Action::Draw).unwrap();
    assert_eq!(three.zone(zone(&three, ZoneRole::Waste, 0)).len(), 3);
    assert!(three.undo());
    for _ in 0..260 {
        for _ in 0..9 {
            three.apply(Action::Draw).unwrap();
        }
    }
    assert!(three.can_apply(Action::Draw));
    assert_conserved(&three);
}

#[test]
fn staircase_modes_reject_draws_larger_than_the_remaining_deck() {
    use solgame_core::engine::{DealStep, Layout, ZoneSpec};
    use std::sync::Arc;

    for step in [
        DealStep::Staircase(ZoneRole::Tableau),
        DealStep::OpenStaircase(ZoneRole::Tableau),
    ] {
        let mut too_many = (*thoughtful(DrawProfile::Three, Redeals::Unlimited)).clone();
        too_many.deal[0] = step.clone();
        for index in 0..4 {
            too_many.zones.push(ZoneSpec::new(
                format!("extra tableau {index}"),
                ZoneRole::Tableau,
                Layout::FanDown,
                (index, 2),
            ));
        }
        let error = RuleGame::new(Arc::new(too_many), 5).unwrap_err();
        assert!(error.0.contains("not enough cards for staircase"));

        let mut depleted = (*thoughtful(DrawProfile::Three, Redeals::Unlimited)).clone();
        // Each prefix deals seven cards; 24 remain for a 28-card staircase.
        depleted.deal = (0..4)
            .map(|_| DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            })
            .chain([step])
            .collect();
        let error = RuleGame::new(Arc::new(depleted), 5).unwrap_err();
        assert!(error.0.contains("not enough cards for staircase"));
    }
}

#[test]
fn whitehead_opening_recorded_moves_and_single_pass_rewind() {
    let seed = 5;
    let mut generic = RuleGame::new(whitehead(), seed).unwrap();
    assert_eq!(generic.spec().id.as_str(), WHITEHEAD);
    let initial = generic.clone();
    let mut fixture = include_str!("fixtures/thoughtful-seed-5.instances").lines();
    for col in 0..7 {
        let cards = generic.zone(zone(&generic, ZoneRole::Tableau, col));
        assert_eq!(cards.len(), col + 1);
        assert!(cards.iter().all(|card| card.face_up));
        let ids = fixture.next().unwrap();
        assert_eq!(
            cards
                .iter()
                .map(|card| card.instance.0.to_string())
                .collect::<Vec<_>>()
                .join(" "),
            ids
        );
    }
    let stock = generic.zone(zone(&generic, ZoneRole::Stock, 0));
    assert!(stock.iter().all(|card| !card.face_up));
    assert_eq!(
        stock
            .iter()
            .rev()
            .map(|card| card.instance.0.to_string())
            .collect::<Vec<_>>()
            .join(" "),
        fixture.next().unwrap()
    );

    let transfer =
        |column, index, to| Some((Source::Tableau { column, index }, Destination::Tableau(to)));
    let waste_to = |to| Some((Source::Waste, Destination::Tableau(to)));
    // A♥ onto 2♥, then that suited run onto 3♦. Empty column 3 and fill it with J♣.
    let foundation = |from, suit| Some((from, Destination::Foundation(suit)));
    let recorded = [transfer(2, 2, 3), transfer(3, 3, 1), transfer(3, 2, 5)]
        .into_iter()
        .chain([None; 8])
        .chain([foundation(Source::Waste, Suit::Clubs)])
        .chain([None; 4])
        .chain([foundation(Source::Waste, Suit::Clubs)])
        .chain([None; 2])
        .chain([waste_to(5)])
        .chain([None; 4])
        .chain([
            waste_to(5),
            transfer(3, 1, 5),
            foundation(
                Source::Tableau {
                    column: 3,
                    index: 0,
                },
                Suit::Clubs,
            ),
            transfer(0, 0, 3),
            foundation(
                Source::Tableau {
                    column: 1,
                    index: 3,
                },
                Suit::Hearts,
            ),
        ])
        .chain([None; 6]);
    let invalid = transfer(0, 0, 4);
    assert!(!generic
        .legal_actions()
        .contains(&to_generic(&generic, invalid)));
    for step in recorded {
        generic.apply(to_generic(&generic, step)).unwrap();
        assert_conserved(&generic);
    }
    // 3♦ + 2♥ is not a movable group, but a foundation's top card may come back.
    assert!(!generic.can_lift(zone(&generic, ZoneRole::Tableau, 1), 2));
    let back = Some((Source::Foundation(Suit::Hearts), Destination::Tableau(0)));
    assert!(generic.can_apply(to_generic(&generic, back)));
    assert!(generic.zone(zone(&generic, ZoneRole::Stock, 0)).is_empty());
    assert!(!generic.legal_actions().contains(&Action::Draw));
    while generic.undo() {}
    assert_eq!(generic, initial);
}
