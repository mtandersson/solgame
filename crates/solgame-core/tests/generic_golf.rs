use std::sync::Arc;

use solgame_core::engine::{
    golf::{golf, GOLF_NON_WRAPPING},
    Action, DealStep, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::golf::{
    Action as LegacyAction, Game, Outcome as LegacyOutcome, Profile, COLUMNS,
};

fn zones(g: &RuleGame) -> (Vec<ZoneId>, ZoneId, ZoneId) {
    let spec = g.spec();
    (
        spec.zones_of(ZoneRole::Tableau),
        spec.first_of(ZoneRole::Stock).unwrap(),
        spec.first_of(ZoneRole::Waste).unwrap(),
    )
}

fn action(g: &RuleGame, legacy: LegacyAction) -> Action {
    match legacy {
        LegacyAction::Draw => Action::Draw,
        LegacyAction::Play { column } => {
            let (columns, _, waste) = zones(g);
            Action::Move {
                from: columns[column],
                count: 1,
                to: waste,
            }
        }
    }
}

fn assert_parity(g: &RuleGame, legacy: &Game) {
    let view = legacy.view();
    let (columns, stock, waste) = zones(g);
    assert_eq!(columns.len(), COLUMNS);
    for (column, (zone, cards)) in columns.into_iter().zip(view.columns).enumerate() {
        let actual: Vec<_> = g.zone(zone).iter().map(|card| card.card).collect();
        assert_eq!(&actual, cards, "column {column}");
        assert!(g.zone(zone).iter().all(|card| card.face_up));
    }
    assert_eq!(g.zone(stock).len(), view.stock_count);
    assert!(g.zone(stock).iter().all(|card| !card.face_up));
    assert_eq!(g.zone(waste).len(), view.waste_count);
    assert_eq!(g.zone(waste).last().unwrap().card, view.waste_top);
    assert!(g.zone(waste).last().unwrap().face_up);
    assert_eq!(g.move_count(), legacy.move_count());
    assert_eq!(g.redeals_used(), 0);
    assert_eq!(
        g.outcome(),
        match legacy.outcome() {
            LegacyOutcome::InProgress => Outcome::Playing,
            LegacyOutcome::Won => Outcome::Won,
            LegacyOutcome::Stuck => Outcome::Stuck,
        }
    );

    let expected: Vec<_> = legacy
        .legal_actions()
        .into_iter()
        .map(|a| action(g, a))
        .collect();
    let got = g.legal_actions();
    assert_eq!(got.len(), expected.len());
    assert!(expected.iter().all(|a| got.contains(a)));
    for a in (0..COLUMNS)
        .map(|column| LegacyAction::Play { column })
        .chain([LegacyAction::Draw])
    {
        let native_legal = legacy.clone().apply(a).is_ok();
        assert_eq!(g.can_apply(action(g, a)), native_legal, "{a:?}");
    }
}

#[test]
fn seeded_native_win_matches_every_action_board_and_undo() {
    let seed = 0;
    let mut generic = RuleGame::new(golf(), seed).unwrap();
    let mut native = Game::new(seed, Profile::NonWrapping);
    assert_eq!(generic.spec().id.as_str(), GOLF_NON_WRAPPING);
    assert_eq!(generic.spec().shuffle_revision, Game::SHUFFLE_VERSION);
    assert_parity(&generic, &native);
    for token in include_str!("fixtures/golf-seed-0.replay").split_whitespace() {
        let a = if token == "D" {
            LegacyAction::Draw
        } else {
            LegacyAction::Play {
                column: token.parse().unwrap(),
            }
        };
        generic.apply(action(&generic, a)).unwrap();
        native.apply(a).unwrap();
        assert_parity(&generic, &native);
    }
    assert_eq!(generic.move_count(), 51);
    assert_eq!(generic.outcome(), Outcome::Won);
    assert_eq!(native.view().waste_count, 52);
    while native.undo() {
        assert!(generic.undo());
        assert_parity(&generic, &native);
    }
    assert!(!generic.undo());
    assert_eq!(generic, RuleGame::new(golf(), seed).unwrap());
}

#[test]
fn deterministic_playouts_match_and_reach_stuck_without_recycling() {
    let mut stuck = 0;
    for seed in [1, 5, 42, u64::MAX] {
        let mut generic = RuleGame::new(golf(), seed).unwrap();
        let mut native = Game::new(seed, Profile::NonWrapping);
        let mut rng = seed;
        for _ in 0..52 {
            assert_parity(&generic, &native);
            let legal = native.legal_actions();
            if legal.is_empty() {
                break;
            }
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let a = legal[((rng >> 32) as usize) % legal.len()];
            generic.apply(action(&generic, a)).unwrap();
            native.apply(a).unwrap();
        }
        assert_parity(&generic, &native);
        assert!(native.legal_actions().is_empty());
        stuck += usize::from(generic.outcome() == Outcome::Stuck);
        while native.undo() {
            assert!(generic.undo());
        }
        assert_eq!(generic, RuleGame::new(golf(), seed).unwrap());
    }
    assert!(stuck > 0);
}

#[test]
fn terminal_win_never_offers_draw_even_if_stock_remains() {
    let mut spec = (*golf()).clone();
    spec.zones
        .retain(|zone| zone.role != ZoneRole::Tableau || zone.name == "tableau1");
    spec.deal[0] = DealStep::BatchEach {
        role: ZoneRole::Tableau,
        count: 1,
        face_up: true,
    };
    let spec = Arc::new(spec);
    let (mut game, action) = (0..128)
        .find_map(|seed| {
            let g = RuleGame::new(spec.clone(), seed).unwrap();
            let a = action(&g, LegacyAction::Play { column: 0 });
            g.can_apply(a).then_some((g, a))
        })
        .expect("one-card fixture with an adjacent opening waste");
    game.apply(action).unwrap();
    let (_, stock, _) = zones(&game);
    assert_eq!(game.outcome(), Outcome::Won);
    assert_eq!(game.zone(stock).len(), 50);
    assert!(game.legal_actions().is_empty());
    assert!(!game.can_apply(Action::Draw));
    assert!(game.undo());
    assert!(game.legal_actions().contains(&Action::Draw));
}

#[test]
fn adjacent_link_checks_both_directions_but_never_wraps() {
    use solgame_core::{Card, Rank, Suit};
    let onto = golf().rules[0].onto;
    let card = |rank, suit| Card { rank, suit };
    let ace = card(Rank::Ace, Suit::Hearts);
    let two = card(Rank::Two, Suit::Spades);
    let king = card(Rank::King, Suit::Clubs);
    assert!(onto.holds(ace, two) && onto.holds(two, ace));
    assert!(!onto.holds(ace, king) && !onto.holds(king, ace));
    assert!(!onto.holds(ace, card(Rank::Ace, Suit::Clubs)));
}

#[test]
fn invalid_deal_batch_returns_error_instead_of_panicking() {
    let mut spec = (*golf()).clone();
    spec.deal[0] = DealStep::BatchEach {
        role: ZoneRole::Tableau,
        count: 8,
        face_up: true,
    };
    let error = RuleGame::new(Arc::new(spec), 0).unwrap_err();
    assert!(error.0.contains("not enough cards"));
}
