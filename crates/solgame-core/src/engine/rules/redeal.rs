//! Validation and execution of manual redeals for gap rows and fans.

use super::opening::shuffle;
use super::{CardState, IllegalMove, RuleGame, ZoneRole};

impl RuleGame {
    pub(super) fn check_redeal(&self) -> Result<(), IllegalMove> {
        if let Some(batch) = self.spec.ordered_fans() {
            return if self.ordered_fans_change(usize::from(batch)) {
                Ok(())
            } else {
                Err(IllegalMove::NotPlayable)
            };
        }
        let limit = self.spec.manual_redeal_limit().ok_or(IllegalMove::NoRule)?;
        if self.state.redeals_used >= limit {
            return Err(IllegalMove::NoRedeals);
        }
        if !self.actions_without_redeal().is_empty() {
            return Err(IllegalMove::NotPlayable);
        }
        Ok(())
    }

    pub(super) fn redeal_gap_rows(&mut self) {
        let prefixes: [usize; 4] = std::array::from_fn(|row| self.gap_prefix(row));
        let mut loose = Vec::new();
        let mut targets = Vec::new();
        for (row, prefix) in prefixes.into_iter().enumerate() {
            for column in prefix..13 {
                let index = row * 13 + column;
                if let Some(card) = self.state.zones[index].pop() {
                    loose.push(card);
                }
                if column != prefix {
                    targets.push(index);
                }
            }
        }
        self.shuffle_redeal(&mut loose);
        debug_assert_eq!(loose.len(), targets.len());
        for (index, card) in targets.into_iter().zip(loose) {
            self.state.zones[index].push(card);
        }
    }

    fn shuffle_redeal(&mut self, loose: &mut [CardState]) {
        self.state.redeals_used += 1;
        // Revision-1 stream: separate the redeals from initial dealing and each other.
        let seed = self.seed.wrapping_add(
            0xd1b5_4a32_d192_ed03_u64.wrapping_mul(u64::from(self.state.redeals_used)),
        );
        shuffle(loose, seed);
    }

    pub(super) fn redeal_fans(&mut self, batch: usize) {
        let fans = self.spec.zones_of(ZoneRole::Tableau);
        // Gather cards bottom-to-top within each fan, in zone order.
        let mut loose = Vec::new();
        for &fan in &fans {
            loose.append(&mut self.state.zones[fan.index()]);
        }
        self.shuffle_redeal(&mut loose);
        debug_assert!(loose.len() <= fans.len() * batch);
        for (fan, cards) in fans.into_iter().zip(loose.chunks(batch)) {
            self.state.zones[fan.index()].extend_from_slice(cards);
        }
    }

    pub(super) fn ordered_fans_change(&self, batch: usize) -> bool {
        let fans = self.spec.zones_of(ZoneRole::Tableau);
        let mut remaining = fans.iter().map(|&fan| self.zone(fan).len()).sum::<usize>();
        if remaining > fans.len() * batch {
            return false;
        }
        // Repartitioning leaves the global top-first stream unchanged. It can
        // change the board only if at least one fan's length changes.
        fans.into_iter().any(|fan| {
            let count = remaining.min(batch);
            remaining -= count;
            self.zone(fan).len() != count
        })
    }

    pub(super) fn redeal_ordered_fans(&mut self, batch: usize) {
        let fans = self.spec.zones_of(ZoneRole::Tableau);
        let mut loose = Vec::new();
        for &fan in &fans {
            loose.extend(self.state.zones[fan.index()].drain(..).rev());
        }
        // The global stream and batch order are top-first, but stored piles
        // are bottom-first. This deliberately does not touch the finite counter.
        for (fan, cards) in fans.into_iter().zip(loose.chunks(batch)) {
            self.state.zones[fan.index()].extend(cards.iter().rev().copied());
        }
    }
}
