//! Opening presentation only. The board and its hitboxes never move.
use macroquad::prelude::Rect;

#[derive(Clone, Copy, Default)]
pub struct DealMotion(Option<f32>);

impl DealMotion {
    const STAGGER: f32 = 0.024;
    const FLIGHT: f32 = 0.24;
    const DURATION: f32 = 9.0 * Self::STAGGER + Self::FLIGHT;

    pub fn begin(&mut self, reduced_motion: bool) {
        self.0 = (!reduced_motion).then_some(0.0);
    }

    pub fn advance(&mut self, dt: f32, interrupted: bool) {
        if interrupted {
            self.0 = None;
        } else if let Some(time) = self.0 {
            let time = time + if dt.is_finite() { dt.max(0.0) } else { 0.0 };
            self.0 = (time < Self::DURATION).then_some(time);
        }
    }

    /// Animation occupies the 6px immediately left of a column, never its hit area.
    pub fn accent(self, column: usize, card: Rect) -> Option<(Rect, f32)> {
        let age = self.0? - column as f32 * Self::STAGGER;
        let phase = age / Self::FLIGHT;
        if !(0.0..1.0).contains(&phase) {
            return None;
        }
        let progress = 1.0 - (1.0 - phase).powi(3);
        let y = card.y - 20.0 + progress * card.h * 0.75;
        let height = 8.0 + phase * 14.0;
        let opacity = (std::f32::consts::PI * phase).sin();
        Some((Rect::new(card.x - 6.0, y, 3.0, height), opacity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TARGET: Rect = Rect::new(220., 300., 86., 108.);

    #[test]
    fn short_stagger_has_no_effect_after_settling() {
        let mut motion = DealMotion::default();
        motion.begin(false);
        motion.advance(0.25, false);
        assert!(motion.accent(0, TARGET).is_none());
        assert!(motion.accent(9, TARGET).is_some());
        motion.advance(0.3, false);
        assert!(motion.accent(9, TARGET).is_none());
    }

    #[test]
    fn foreground_and_gutter_are_disjoint_at_all_times() {
        let mut motion = DealMotion::default();
        motion.begin(false);
        for _ in 0..50 {
            for column in 0..10 {
                if let Some((r, _)) = motion.accent(column, TARGET) {
                    assert!(r.right() < TARGET.x);
                    assert!(r.x >= TARGET.x - 6.0);
                }
            }
            motion.advance(0.01, false);
        }
    }

    #[test]
    fn input_or_transition_clears_accent_without_changing_hit_bounds() {
        let mut motion = DealMotion::default();
        motion.begin(false);
        motion.advance(0.1, false);
        let center = TARGET.center();
        assert!(TARGET.contains(center));
        assert!(motion.accent(0, TARGET).is_some());
        motion.advance(0.0, true);
        assert!(motion.accent(0, TARGET).is_none());
        assert!(TARGET.contains(center));
    }

    #[test]
    fn reduced_motion_never_draws_even_after_replacement() {
        let mut motion = DealMotion::default();
        for _ in 0..2 {
            motion.begin(true);
            assert!(motion.accent(0, TARGET).is_none());
        }
    }
}
