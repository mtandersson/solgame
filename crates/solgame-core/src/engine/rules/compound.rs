//! Read-only planning for compound transfers through empty columns.

use super::super::spec::{RankStep, SuitRule};
use super::{EmptyAccepts, MaxRun, RuleGame, ZoneId, ZoneRole};

impl RuleGame {
    /// Match a visible linked run and split it into ordinary legal units.
    pub(super) fn buffered_chunks(&self, from: ZoneId, count: usize) -> Option<Vec<u8>> {
        let rule = self.rule_for(ZoneRole::Tableau, ZoneRole::Tableau)?;
        let singles = match rule.max_run {
            MaxRun::OneWithEmptyBuffers | MaxRun::OneWithZoneBuffers
                if matches!(
                    rule.onto.rank,
                    RankStep::Descending
                        | RankStep::DescendingShort
                        | RankStep::Ascending
                        | RankStep::Adjacent
                        | RankStep::DescendingWrap
                        | RankStep::AscendingWrap
                        | RankStep::AdjacentWrap
                ) =>
            {
                true
            }
            MaxRun::UnlimitedWithEmptyBuffers
                if matches!(
                    rule.run.rank,
                    RankStep::Descending | RankStep::DescendingWrap | RankStep::Ascending
                ) && rule.run.rank == rule.onto.rank
                    && rule.run.suit == SuitRule::Same =>
            {
                false
            }
            _ => return None,
        };
        if self.role(from) != Some(ZoneRole::Tableau)
            || (rule.max_run != MaxRun::OneWithZoneBuffers && rule.empty != EmptyAccepts::Any)
            || !(2..=13).contains(&count)
            || self.spec.zones[from.index()]
                .blocked_by
                .iter()
                .any(|&zone| !self.zone(zone).is_empty())
        {
            return None;
        }
        // A temporary gap must survive every ordinary step of the proof.
        // Inspect only the refill supply's occupancy, never its hidden cards.
        if self.spec.refill.is_some_and(|refill| {
            refill.to == ZoneRole::Tableau
                && self
                    .spec
                    .zones_of(refill.from)
                    .into_iter()
                    .any(|zone| !self.zone(zone).is_empty())
        }) {
            return None;
        }
        let pile = self.zone(from);
        let start = pile.len().checked_sub(count)?;
        let run = pile.get(start..)?;
        // Only the selected, exposed cards define the packets. The primitive
        // proof below checks any flip beneath the selected cards.
        if !run.iter().all(|card| card.face_up) {
            return None;
        }
        if singles {
            if !self.is_run(run, rule.onto) {
                return None;
            }
            return Some(vec![1; count]);
        }
        let mut chunks = vec![1];
        let mut packet = 0;
        for next in 1..count {
            // A packet follows its ordinary run link; restoring a distinct
            // packet follows the ordinary landing link. Both preserve rank
            // direction, including the wrap in an explicitly opted-in game.
            if self.is_run(&run[packet..=next], self.run_link(from, rule)) {
                *chunks.last_mut().expect("one chunk") += 1;
            } else if self.is_run(&run[next - 1..=next], rule.onto) {
                packet = next;
                chunks.push(1);
            } else {
                // The restored packet must be able to land on the packet below it.
                return None;
            }
        }
        (chunks.len() > 1).then_some(chunks)
    }

    /// Choose a distinct initially empty column for each parked packet. For
    /// restricted profiles only an explicit per-zone override can opt it in.
    pub(super) fn empty_buffer_plan(
        &self,
        to: Option<ZoneId>,
        chunks: &[u8],
    ) -> Option<Vec<(ZoneId, u8)>> {
        let rule = self.rule_for(ZoneRole::Tableau, ZoneRole::Tableau)?;
        let mut available: Vec<_> = self
            .spec
            .zones_of(ZoneRole::Tableau)
            .into_iter()
            .filter(|&zone| {
                let spec = &self.spec.zones[zone.index()];
                let accepts = match rule.max_run {
                    MaxRun::OneWithZoneBuffers => spec.empty_override,
                    _ => Some(spec.empty_override.unwrap_or(rule.empty)),
                };
                Some(zone) != to
                    && self.zone(zone).is_empty()
                    && accepts == Some(EmptyAccepts::Any)
                    && spec.fixed_suit.is_none()
                    && spec
                        .blocked_by
                        .iter()
                        .all(|&blocker| self.zone(blocker).is_empty())
            })
            .collect();
        let mut parked = Vec::with_capacity(chunks.len());
        for &count in chunks.iter().rev() {
            let at = available.iter().position(|&zone| {
                self.spec.zones[zone.index()]
                    .capacity
                    .is_none_or(|capacity| count <= capacity)
            })?;
            parked.push((available.remove(at), count));
        }
        Some(parked)
    }

    /// May pick up this linked sequence for an explicit drag or keyboard transfer.
    /// The destination is still checked using the ordinary engine and proof.
    pub fn can_lift_compound(&self, from: ZoneId, count: usize) -> bool {
        self.buffered_chunks(from, count)
            .is_some_and(|chunks| self.empty_buffer_plan(None, &chunks[1..]).is_some())
    }
}
