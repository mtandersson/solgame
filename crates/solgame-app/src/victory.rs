//! Presentation-only cascade; coordinates are offsets in card widths/heights.
#[derive(Default)]
pub struct Victory {
    latched: bool,
    elapsed: Option<f32>,
}

#[derive(Debug, PartialEq)]
pub struct FlyingCard {
    pub foundation: usize,
    pub rank: u8,
    pub dx: f32,
    pub dy: f32,
}

impl Victory {
    /// Call once per frame. Reset to Default on a new deal.
    pub fn update(&mut self, won: bool, reduced: bool, skip: bool, dt: f32) {
        if !won {
            *self = Self::default();
            return;
        }
        if !self.latched {
            self.latched = true;
            self.elapsed = Some(0.0);
        }
        if skip || reduced {
            self.elapsed = None;
        } else if let Some(t) = self.elapsed {
            let next = t + if dt.is_finite() { dt.max(0.0) } else { 0.0 };
            self.elapsed = (next < 3.2).then_some(next);
        }
    }

    pub fn active(&self) -> bool {
        self.elapsed.is_some()
    }

    /// Number of cards no longer on the visual stack, including those off screen.
    pub fn departed(&self, foundation: usize) -> usize {
        self.elapsed.map_or(0, |time| {
            (0..13)
                .take_while(|rank| time >= 0.15 + (rank * 4 + foundation) as f32 * 0.032)
                .count()
        })
    }

    /// Render over the unchanged won board, relative to each foundation's origin.
    pub fn cards(&self) -> impl Iterator<Item = FlyingCard> + '_ {
        (0..52usize).filter_map(move |i| {
            let age = self.elapsed? - 0.15 - i as f32 * 0.032;
            let t = age / 1.4;
            if !(0.0..1.0).contains(&t) {
                return None;
            }
            let foundation = i % 4;
            let drift = (foundation as f32 - 1.5) * 1.4;
            Some(FlyingCard {
                foundation,
                rank: 13 - (i / 4) as u8,
                dx: drift * t + (i % 3) as f32 * 0.18 * t * t,
                dy: -2.0 * t + 9.0 * t * t,
            })
        })
    }
}

/// FreeCell must observe a real win edge, then let its final card glide finish.
#[derive(Default)]
pub struct FreeVictory {
    pub cascade: Victory,
    attempt: Option<solgame_app::history::AttemptId>,
    pending: bool,
}

impl FreeVictory {
    pub fn select(&mut self, attempt: Option<solgame_app::history::AttemptId>) {
        if self.attempt != attempt {
            *self = Self {
                attempt,
                ..Self::default()
            };
        }
    }

    pub fn busy(&self) -> bool {
        self.pending || self.cascade.active()
    }

    pub fn dismiss(&mut self) {
        self.pending = false;
        self.cascade.update(true, false, true, 0.0);
    }

    pub fn update(&mut self, was_won: bool, won: bool, flights: bool, reduced: bool, dt: f32) {
        if !won {
            self.pending = false;
            self.cascade = Victory::default();
        } else if reduced {
            self.dismiss();
        } else if self.cascade.active() {
            self.cascade.update(true, false, false, dt);
        } else {
            self.pending |= !was_won;
            if self.pending && !flights {
                self.pending = false;
                self.cascade.update(true, false, false, 0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cascade_stages_and_expires() {
        let mut v = Victory::default();
        v.update(true, false, false, 0.16);
        let c: Vec<_> = v.cards().collect();
        assert_eq!(c.len(), 1);
        assert_eq!(v.departed(0), 1);
        assert_eq!(v.departed(1), 0);
        assert_eq!((c[0].foundation, c[0].rank), (0, 13));
        v.update(true, false, false, 3.2);
        v.update(true, false, false, 0.0);
        assert!(!v.active());
    }
    #[test]
    fn dismiss_and_reduce_never_replay_until_new_win() {
        for (reduce, skip) in [(true, false), (false, true)] {
            let mut v = Victory::default();
            v.update(true, reduce, skip, 0.0);
            v.update(true, false, false, 0.2);
            assert!(!v.active());
            assert_eq!(v.cards().count(), 0);
            v.update(false, false, false, 0.0);
            v.update(true, false, false, 0.0);
            assert!(v.active());
        }
    }
}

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
        Some((card, layout.slot(crate::Zone::Waste).unwrap()))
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
