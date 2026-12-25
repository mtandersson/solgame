use std::sync::Arc;

use solgame_core::engine::{
    golf::{golf, GOLF_NON_WRAPPING},
    Action, DealStep, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};

fn zones(g: &RuleGame) -> (Vec<ZoneId>, ZoneId, ZoneId) {
    let spec = g.spec();
    (
        spec.zones_of(ZoneRole::Tableau),
        spec.first_of(ZoneRole::Stock).unwrap(),
        spec.first_of(ZoneRole::Waste).unwrap(),
    )
}

/// Draw, or play the top card of a column to the waste.
fn action(g: &RuleGame, column: Option<usize>) -> Action {
    let Some(column) = column else {
        return Action::Draw;
    };
    let (columns, _, waste) = zones(g);
    Action::Move {
        from: columns[column],
        count: 1,
        to: waste,
    }
}

#[test]
fn seeded_win_replays_and_rewinds() {
    let mut game = RuleGame::new(golf(), 0).unwrap();
    assert_eq!(game.spec().id.as_str(), GOLF_NON_WRAPPING);
    for token in include_str!("fixtures/golf-seed-0.replay").split_whitespace() {
        let column = (token != "D").then(|| token.parse().unwrap());
        game.apply(action(&game, column)).unwrap();
    }
    assert_eq!(game.move_count(), 51);
    assert_eq!(game.outcome(), Outcome::Won);
    assert_eq!(game.zone(zones(&game).2).len(), 52);
    while game.undo() {}
    assert_eq!(game, RuleGame::new(golf(), 0).unwrap());
}

#[test]
fn playouts_reach_stuck_without_recycling() {
    let mut stuck = 0;
    for seed in [1, 5, 42, u64::MAX] {
        let mut game = RuleGame::new(golf(), seed).unwrap();
        let mut rng = seed;
        while let legal @ [_, ..] = game.legal_actions().as_slice() {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            game.apply(legal[((rng >> 32) as usize) % legal.len()])
                .unwrap();
            assert_eq!(game.redeals_used(), 0);
        }
        stuck += usize::from(game.outcome() == Outcome::Stuck);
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
            let a = action(&g, Some(0));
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
