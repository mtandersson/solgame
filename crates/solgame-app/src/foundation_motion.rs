//! View-only confirmation of successful Klondike foundation transfers.
use solgame_core::{
    engine::{RuleGame, ZoneRole},
    Suit,
};
use std::cmp::Ordering;

const DURATION: f64 = 0.26;

#[derive(Default)]
pub struct FoundationMotion {
    started: [Option<f64>; 4],
}

impl FoundationMotion {
    /// Cards on each suit's home.
    pub fn lengths(game: &RuleGame) -> [usize; 4] {
        let spec = game.spec();
        let homes = spec.zones_of(ZoneRole::Foundation);
        Suit::ALL.map(|suit| {
            homes
                .iter()
                .find(|zone| spec.zones[zone.index()].fixed_suit == Some(suit))
                .map_or(0, |&zone| game.zone(zone).len())
        })
    }

    /// One pulse per suit; rapid arrivals refresh the existing pulse, never queue.
    pub fn observe(&mut self, before: [usize; 4], after: [usize; 4], now: f64) {
        for (index, (previous, current)) in before.into_iter().zip(after).enumerate() {
            match current.cmp(&previous) {
                Ordering::Greater => {
                    self.started[index] = crate::motion_speed::animated().then_some(now)
                }
                Ordering::Less => self.started[index] = None,
                Ordering::Equal => {}
            }
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn active(&self, now: f64) -> impl Iterator<Item = (Suit, f32)> + '_ {
        Suit::ALL
            .into_iter()
            .zip(self.started)
            .filter_map(move |(suit, start)| {
                let progress =
                    (now - start?) / (DURATION * f64::from(crate::motion_speed::stretch()));
                (0.0..1.0)
                    .contains(&progress)
                    .then_some((suit, progress as f32))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_growth_pulses_and_it_expires() {
        let mut motion = FoundationMotion::default();
        motion.observe([0, 0, 1, 0], [1, 0, 0, 0], 1.0);
        assert_eq!(motion.active(1.0).collect::<Vec<_>>(), [(Suit::Clubs, 0.)]);
        assert_eq!(motion.active(1.27).count(), 0);
    }

    #[test]
    fn repeated_arrival_refreshes_one_slot_and_reset_discards_all() {
        let mut motion = FoundationMotion::default();
        motion.observe([0; 4], [1, 0, 0, 0], 1.0);
        motion.observe([1, 0, 0, 0], [2, 1, 0, 0], 1.2);
        assert_eq!(motion.active(1.3).count(), 2);
        motion.observe([2, 1, 0, 0], [1, 1, 0, 0], 1.31);
        assert_eq!(
            motion.active(1.32).map(|p| p.0).collect::<Vec<_>>(),
            [Suit::Diamonds]
        );
        motion.clear();
        assert_eq!(motion.active(1.32).count(), 0);
    }
}
