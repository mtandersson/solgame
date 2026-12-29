//! Read-only planning for compound transfers through empty columns and cells.

use std::collections::HashSet;
use std::ops::Range;

use super::super::spec::{RankStep, SuitRule};
use super::{Card, EmptyAccepts, MaxRun, RuleGame, ZoneId, ZoneRole};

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
        let mut chunks = Vec::new();
        let mut size = 1;
        let mut packet = 0;
        for next in 1..count {
            // A packet follows its ordinary run link; restoring a distinct
            // packet follows the ordinary landing link. Both preserve rank
            // direction, including the wrap in an explicitly opted-in game.
            if self.is_run(&run[packet..=next], self.run_link(from, rule)) {
                size += 1;
            } else if self.is_run(&run[next - 1..=next], rule.onto) {
                packet = next;
                chunks.push(std::mem::replace(&mut size, 1));
            } else {
                // The restored packet must be able to land on the packet below it.
                return None;
            }
        }
        chunks.push(size);
        (chunks.len() > 1).then_some(chunks)
    }

    /// Empty columns where cards may wait. For restricted profiles only an explicit
    /// per-zone override can opt a column in.
    fn empty_buffers(&self, to: Option<ZoneId>) -> Vec<ZoneId> {
        let Some(rule) = self.rule_for(ZoneRole::Tableau, ZoneRole::Tableau) else {
            return Vec::new();
        };
        let mut buffers = self.spec.zones_of(ZoneRole::Tableau);
        buffers.retain(|&zone| {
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
        });
        buffers
    }

    /// The ordinary moves that bring the last `count` cards of `from` to `to`, by way
    /// of the cells and empty columns. `None` when those have no room.
    pub fn compound_steps(&self, from: ZoneId, count: usize, to: ZoneId) -> Option<Vec<Step>> {
        self.steps(from, count, Some(to))
    }

    /// As [`RuleGame::compound_steps`]. Without `to`, whether some column could be reached.
    fn steps(&self, from: ZoneId, count: usize, to: Option<ZoneId>) -> Option<Vec<Step>> {
        let chunks = self.buffered_chunks(from, count)?;
        let pile = self.zone(from);
        let mut carrier = Carrier {
            game: self,
            run: pile[pile.len() - count..].iter().map(|c| c.card).collect(),
            packets: chunks
                .iter()
                .enumerate()
                .flat_map(|(packet, &size)| std::iter::repeat_n(packet, size.into()))
                .collect(),
            buffers: self.empty_buffers(to),
            stuck: HashSet::new(),
        };
        // Any name will do for a target that is not chosen yet.
        carrier.carry(0..count, 0, from, to.unwrap_or(from))
    }

    /// Whether a cell takes `card` from a column on top of `waiting` more cards.
    fn has_room(&self, cell: ZoneId, waiting: usize, card: Card) -> bool {
        let Some(rule) = self.rule_for(ZoneRole::Tableau, ZoneRole::Cell) else {
            return false;
        };
        let held = self.zone(cell).len() + waiting;
        let room = self.spec.zones[cell.index()].capacity;
        room.is_none_or(|room| held < usize::from(room))
            && if held == 0 {
                self.vacancy(cell).is_some_and(|takes| takes.accepts(card))
            } else {
                rule.onto.rank == RankStep::Any && self.is_open(cell)
            }
    }

    /// Whether `card` on an empty cell would send the tops of all cells home together.
    fn completes_a_set(&self, waiting: &[(ZoneId, Card)], cell: ZoneId, card: Card) -> bool {
        let Some(rule) = self
            .spec
            .collect
            .filter(|rule| rule.across && rule.from == ZoneRole::Cell)
        else {
            return false;
        };
        self.spec.zones_of(ZoneRole::Cell).into_iter().all(|zone| {
            let parked = waiting.iter().rev().find(|(at, _)| *at == zone);
            let top = parked
                .map(|&(_, card)| card)
                .or_else(|| self.zone(zone).last().map(|top| top.card));
            zone == cell || top.is_some_and(|top| rule.link.holds(top, card))
        })
    }

    /// May pick up this linked sequence for an explicit drag or keyboard transfer.
    /// The destination is still checked using the ordinary engine and proof.
    pub fn can_lift_compound(&self, from: ZoneId, count: usize) -> bool {
        self.steps(from, count, None).is_some()
    }
}

/// So many cards from one pile to another.
pub type Step = (ZoneId, u8, ZoneId);

/// Works out how a run gets across, from the empty places alone.
struct Carrier<'a> {
    game: &'a RuleGame,
    run: Vec<Card>,
    /// The packet of every card. The cards of one packet may move together.
    packets: Vec<usize>,
    buffers: Vec<ZoneId>,
    /// Cards that the empty columns from this one on cannot carry.
    stuck: HashSet<(usize, usize, usize)>,
}

impl Carrier<'_> {
    /// Moves these cards, which lie on top of `from`, with the empty columns from
    /// `next` on. Everything that waits on the way is back when they have arrived.
    fn carry(
        &mut self,
        cards: Range<usize>,
        next: usize,
        from: ZoneId,
        to: ZoneId,
    ) -> Option<Vec<Step>> {
        let key = (cards.start, cards.end, next);
        if self.stuck.contains(&key) {
            return None;
        }
        let steps = self
            .by_cells(&cards, from, to)
            .or_else(|| self.by_column(&cards, next, from, to));
        if steps.is_none() {
            self.stuck.insert(key);
        }
        steps
    }

    /// The lowest packet goes at once, with every card above it in a cell.
    fn by_cells(&self, cards: &Range<usize>, from: ZoneId, to: ZoneId) -> Option<Vec<Step>> {
        let above = cards
            .clone()
            .find(|&card| self.packets[card] != self.packets[cards.start])
            .unwrap_or(cards.end);
        let cells = self.game.spec.zones_of(ZoneRole::Cell);
        let mut waiting: Vec<(ZoneId, Card)> = Vec::new();
        for &card in self.run[above..cards.end].iter().rev() {
            let cell = cells.iter().copied().find(|&cell| {
                let there = waiting.iter().filter(|(zone, _)| *zone == cell).count();
                self.game.has_room(cell, there, card)
                    && !self.game.completes_a_set(&waiting, cell, card)
            })?;
            waiting.push((cell, card));
        }
        let mut steps: Vec<Step> = waiting.iter().map(|&(cell, _)| (from, 1, cell)).collect();
        steps.push((from, (above - cards.start) as u8, to));
        steps.extend(waiting.iter().rev().map(|&(cell, _)| (cell, 1, to)));
        Some(steps)
    }

    /// The upper cards wait together in an empty column, as few as will do.
    fn by_column(
        &mut self,
        cards: &Range<usize>,
        next: usize,
        from: ZoneId,
        to: ZoneId,
    ) -> Option<Vec<Step>> {
        let buffer = *self.buffers.get(next)?;
        let room = self.game.spec.zones[buffer.index()].capacity;
        if let Some(steps) = self.carry(cards.clone(), next + 1, from, to) {
            return Some(steps);
        }
        for middle in (cards.start + 1..cards.end).rev() {
            if room.is_some_and(|room| cards.end - middle > usize::from(room)) {
                break;
            }
            let (lower, upper) = (cards.start..middle, middle..cards.end);
            let Some(mut steps) = self.carry(upper.clone(), next + 1, from, buffer) else {
                continue;
            };
            let Some(lowest) = self.carry(lower, next + 1, from, to) else {
                continue;
            };
            steps.extend(lowest);
            steps.extend(self.carry(upper, next + 1, buffer, to)?);
            return Some(steps);
        }
        None
    }
}
