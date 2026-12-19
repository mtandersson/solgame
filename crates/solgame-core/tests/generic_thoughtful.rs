use std::collections::HashSet;

use solgame_core::engine::{
    klondike::{thoughtful, whitehead, THOUGHTFUL, WHITEHEAD},
    Action, Game as _, Outcome, Redeals, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Destination, DrawProfile, Game, Move, Source, Suit};

fn zone(g: &RuleGame, role: ZoneRole, index: usize) -> ZoneId {
    g.spec().zones_of(role)[index]
}

fn to_generic(g: &RuleGame, native: Move) -> Action {
    let Move::Transfer { from, to } = native else {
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

fn candidates(g: &RuleGame) -> Vec<Move> {
    let mut sources = vec![Source::Waste];
    sources.extend(Suit::ALL.map(Source::Foundation));
    for col in 0..7 {
        sources.extend(
            (0..g.zone(zone(g, ZoneRole::Tableau, col)).len())
                .map(|index| Source::Tableau { column: col, index }),
        );
    }
    let mut moves = vec![Move::Draw];
    for from in sources {
        moves.extend(
            (0..7)
                .map(Destination::Tableau)
                .chain(Suit::ALL.map(Destination::Foundation))
                .map(|to| Move::Transfer { from, to }),
        );
    }
    moves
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

fn parity(g: &RuleGame, native: &Game) {
    for (column, id) in g.spec().zones_of(ZoneRole::Tableau).into_iter().enumerate() {
        let pile = g.zone(id);
        assert!(pile.iter().all(|card| card.face_up));
        assert_eq!(
            pile.iter().map(|card| card.card).collect::<Vec<_>>(),
            native
                .column(column)
                .iter()
                .map(|card| card.card)
                .collect::<Vec<_>>()
        );
        assert!(native.column(column).iter().all(|card| card.face_up));
    }
    assert_eq!(
        g.zone(zone(g, ZoneRole::Stock, 0)).len(),
        native.stock_len()
    );
    assert_eq!(
        g.zone(zone(g, ZoneRole::Waste, 0))
            .iter()
            .map(|card| card.card)
            .collect::<Vec<_>>(),
        native.waste()
    );
    for suit in Suit::ALL {
        let pile = g.zone(zone(g, ZoneRole::Foundation, suit as usize));
        assert_eq!(
            pile.iter().map(|card| card.card).collect::<Vec<_>>(),
            native.foundation(suit)
        );
    }
    assert_eq!(g.move_count(), native.move_count());
    assert_eq!(g.outcome() == Outcome::Won, native.is_won());
    assert_conserved(g);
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
    let native = Game::thoughtful(5);
    let closed = Game::with_draw_profile(5, DrawProfile::Three);
    assert!(!closed.is_thoughtful());
    assert!(native.is_thoughtful());
    parity(&g, &native);
    for column in 0..7 {
        let cards = g.zone(zone(&g, ZoneRole::Tableau, column));
        assert_eq!(cards.len(), column + 1);
        assert_eq!(
            cards.iter().map(|c| c.instance.0).collect::<Vec<_>>(),
            fixture.next().unwrap()
        );
        assert_eq!(
            native
                .column(column)
                .iter()
                .map(|c| c.card)
                .collect::<Vec<_>>(),
            closed
                .column(column)
                .iter()
                .map(|c| c.card)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            closed.column(column).iter().filter(|c| c.face_up).count(),
            1
        );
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
fn public_draw_three_matches_native_rules_after_deterministic_moves_and_undo() {
    for seed in [0, 5, 42, u64::MAX] {
        let mut g =
            RuleGame::new(thoughtful(DrawProfile::Three, Redeals::Unlimited), seed).unwrap();
        let mut native = Game::thoughtful(seed);
        let initial = g.clone();
        let mut rng = seed;
        for _ in 0..48 {
            parity(&g, &native);
            let mut legal = vec![];
            for candidate in candidates(&g) {
                let allowed = native.can_apply(candidate);
                assert_eq!(
                    g.can_apply(to_generic(&g, candidate)),
                    allowed,
                    "seed {seed}: {candidate:?}"
                );
                if allowed {
                    legal.push(candidate);
                }
            }
            assert_eq!(g.legal_actions().len(), legal.len());
            if legal.is_empty() || native.is_won() {
                break;
            }
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mv = legal[((rng >> 32) as usize) % legal.len()];
            g.apply(to_generic(&g, mv)).unwrap();
            native.apply(mv).unwrap();
        }
        parity(&g, &native);
        while native.undo() {
            assert!(g.undo());
            parity(&g, &native);
        }
        assert_eq!(g, initial);
    }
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
    let mut native = Game::whitehead(seed);
    assert_eq!(generic.spec().id.as_str(), WHITEHEAD);
    let initial = generic.clone();
    let native_initial = native.clone();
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

    let transfer = |column, index, to| Move::Transfer {
        from: Source::Tableau { column, index },
        to: Destination::Tableau(to),
    };
    let waste_to = |to| Move::Transfer {
        from: Source::Waste,
        to: Destination::Tableau(to),
    };
    // A♥ onto 2♥, then that suited run onto 3♦. Empty column 3 and fill it with J♣.
    let foundation = |from, suit| Move::Transfer {
        from,
        to: Destination::Foundation(suit),
    };
    let recorded = [transfer(2, 2, 3), transfer(3, 3, 1), transfer(3, 2, 5)]
        .into_iter()
        .chain([Move::Draw; 8])
        .chain([foundation(Source::Waste, Suit::Clubs)])
        .chain([Move::Draw; 4])
        .chain([foundation(Source::Waste, Suit::Clubs)])
        .chain([Move::Draw; 2])
        .chain([waste_to(5)])
        .chain([Move::Draw; 4])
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
        .chain([Move::Draw; 6]);
    let invalid = transfer(0, 0, 4);
    assert!(!native.can_apply(invalid));
    assert!(!generic
        .legal_actions()
        .contains(&to_generic(&generic, invalid)));
    for action in recorded {
        let expected = candidates(&generic)
            .into_iter()
            .filter(|mv| native.can_apply(*mv))
            .map(|mv| to_generic(&generic, mv))
            .collect::<Vec<_>>();
        let legal = generic.legal_actions();
        assert_eq!(expected.len(), legal.len());
        assert!(expected.iter().all(|mv| legal.contains(mv)));
        generic.apply(to_generic(&generic, action)).unwrap();
        native.apply(action).unwrap();
        parity(&generic, &native);
    }
    assert!(!native.is_movable_run(1, 1)); // 3♦ + 2♥ is not a movable group.
    assert!(!native.can_apply(Move::Transfer {
        from: Source::Foundation(Suit::Hearts),
        to: Destination::Tableau(0),
    }));
    assert_eq!(native.stock_len(), 0);
    assert!(!native.can_apply(Move::Draw));
    assert!(!generic.legal_actions().contains(&Action::Draw));
    while native.undo() {
        assert!(generic.undo());
        parity(&generic, &native);
    }
    assert_eq!(generic, initial);
    assert_eq!(native, native_initial);
}
