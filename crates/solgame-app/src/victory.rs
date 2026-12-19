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
