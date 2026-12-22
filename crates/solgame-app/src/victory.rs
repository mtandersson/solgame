//! Presentation-only win cascade.
use macroquad::prelude::Rect;
use solgame_app::{board::BoardLayout, generic_board::GenericBoard};
use solgame_core::{
    engine::{RuleGame, ZoneRole},
    Card,
};

/// Preserve the actual cards and landing piles, including multiple packs.
#[derive(Default)]
pub struct PileCascade {
    cards: Vec<(Card, Rect)>,
    elapsed: f32,
}

impl PileCascade {
    pub fn new(game: &RuleGame, layout: Option<BoardLayout>, reduced: bool) -> Self {
        if reduced {
            return Self::default();
        }
        let board = layout.map(|l| GenericBoard::new(game, l));
        let mut cards = Vec::new();
        for role in [ZoneRole::Foundation, ZoneRole::Discard, ZoneRole::Waste] {
            for id in game.spec().zones_of(role) {
                if game.zone(id).is_empty() {
                    continue;
                }
                let origin = board.as_ref().and_then(|b| b.slot(id)).unwrap_or_else(|| {
                    if role == ZoneRole::Foundation {
                        crate::ui::table::spider::completed_runs_dest()
                    } else {
                        solgame_app::pyramid_board::removed_rect()
                    }
                });
                cards.extend(game.zone(id).iter().rev().map(|c| (c.card, origin)));
            }
            if !cards.is_empty() {
                break;
            }
        }
        Self { cards, elapsed: 0. }
    }
    pub fn active(&self) -> bool {
        !self.cards.is_empty()
    }
    pub fn advance(&mut self, dt: f32, skip: bool) {
        self.elapsed += dt.max(0.);
        if skip || self.elapsed >= 3.2 {
            self.cards.clear();
        }
    }
    pub fn cards(&self) -> impl Iterator<Item = (Card, Rect)> + '_ {
        self.cards
            .iter()
            .enumerate()
            .filter_map(move |(i, &(card, mut r))| {
                let age = self.elapsed - 1.6 * i as f32 / self.cards.len() as f32;
                let t = age / 1.6;
                if !(0.0..1.0).contains(&t) {
                    return None;
                }
                let target = 50. + ((i * 137) % 800) as f32;
                r.x += (target - r.x) * t;
                r.y += 950. * t * t - 230. * t;
                Some((card, r))
            })
    }
}

#[test]
fn pile_cascade_uses_real_cards_and_respects_skip_and_reduced_motion() {
    use solgame_core::engine::{golf::golf, pyramid::pyramid, Action, Game as _};
    let layout = BoardLayout::KLONDIKE;
    let mut game = RuleGame::new(golf(), 5).unwrap();
    game.apply(Action::Draw).unwrap();
    let before = game.clone();
    let mut cascade = PileCascade::new(&game, Some(layout), false);
    let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
    let card = game.zone(waste).last().unwrap().card;
    assert_eq!(
        cascade.cards().next(),
        Some((card, layout.slot(solgame_app::board::Zone::Waste).unwrap()))
    );
    cascade.advance(0.5, false);
    assert!(cascade.active());
    cascade.advance(0., true);
    assert!(!cascade.active());
    assert!(!PileCascade::new(&game, Some(layout), true).active());
    assert_eq!(game, before);
    let mut game = RuleGame::new(pyramid(), 5).unwrap();
    for _ in 0..25 {
        let action = game
            .legal_actions()
            .into_iter()
            .find(|a| *a != Action::Draw)
            .unwrap_or(Action::Draw);
        game.apply(action).unwrap();
        if action != Action::Draw {
            break;
        }
    }
    let mut cascade = PileCascade::new(&game, None, false);
    assert_eq!(
        cascade.cards().next().unwrap().1,
        solgame_app::pyramid_board::removed_rect()
    );
    cascade.advance(3.2, false);
    assert!(!cascade.active());
}
