//! The generic engine: interprets a [`GameSpec`] over zones of cards.

use std::{cmp::Ordering, collections::VecDeque, sync::Arc};

use super::model::{
    Action, CardInstanceId, CardState, Event, Events, Game, GroupSlots, IllegalMove, Outcome, View,
    ZoneView,
};
use super::spec::{
    ClockRule, DealId, DealRowWidth, DealStep, EmptyAccepts, GameSpec, GroupRule, MaxRun, MoveRule,
    PairMatch, PairReach, RankStep, Redeals, SingleRemoval, SpecError, SuitRule, WinRule, ZoneId,
    ZoneRole,
};
use crate::{Card, DealRng, Rank, Suit};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    zones: Vec<Vec<CardState>>,
    redeals_used: u8,
    buried_draw_used: bool,
    /// The zone whose top card a clock-style game plays next.
    active: Option<ZoneId>,
    /// Sizes of the stock draws still lying in the waste, bottom to top, for games
    /// that draw more than one card. The top batch is the fan a player sees.
    waste_batches: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleGame {
    spec: Arc<GameSpec>,
    seed: u64,
    initial_foundation_base: Option<Rank>,
    state: Snapshot,
    /// Full snapshots make undo atomic, including flips and recycling.
    history: crate::History<Snapshot>,
}

impl RuleGame {
    pub fn new(spec: Arc<GameSpec>, seed: u64) -> Result<Self, SpecError> {
        spec.validate()?;
        let mut zones = deal(&spec, seed)?;
        if spec.zones.iter().any(|zone| {
            zone.foundation_indicator.is_some_and(
                |pair| !matches!(zones[pair.source.index()].as_slice(), [marker] if marker.face_up),
            )
        }) {
            return Err(SpecError(format!(
                "{}: each foundation indicator must start as one open card",
                spec.id
            )));
        }
        if spec.gap_redeals().is_some() {
            // Deal all cards before removing the Aces, so their positions form the initial gaps.
            for index in 0..52 {
                if zones[index][0].card.rank == Rank::Ace {
                    let ace = zones[index].pop().expect("validated one-card deal");
                    zones[53].push(ace);
                }
            }
        }
        let initial_foundation_base = if spec.uses_initial_foundation_base() {
            let cards: Vec<_> = spec
                .zones_of(ZoneRole::Foundation)
                .into_iter()
                .flat_map(|home| zones[home.index()].iter())
                .collect();
            let [card] = cards.as_slice() else {
                return Err(SpecError(format!(
                    "{}: initial foundation base needs exactly one opening card",
                    spec.id
                )));
            };
            if !card.face_up {
                return Err(SpecError(format!(
                    "{}: initial foundation base needs a visible opening card",
                    spec.id
                )));
            }
            Some(card.card.rank)
        } else {
            None
        };
        let active = spec
            .clock
            .and_then(|clock| spec.zones_of(clock.role).last().copied());
        Ok(Self {
            spec,
            seed,
            initial_foundation_base,
            state: Snapshot {
                zones,
                redeals_used: 0,
                buried_draw_used: false,
                active,
                waste_batches: Vec::new(),
            },
            history: crate::History::new(),
        })
    }

    /// How many waste cards are shown fanned: the cards of the newest stock draw
    /// that are still there (draw-three games), never an older draw's cards. One
    /// for draw-one games, and at most the whole waste.
    pub fn waste_fan(&self) -> usize {
        let Some(waste) = self.spec.first_of(ZoneRole::Waste) else {
            return 0;
        };
        let len = self.state.zones[waste.index()].len();
        let draw = self.spec.stock.map_or(1, |p| usize::from(p.draw));
        if draw <= 1 {
            return len.min(1);
        }
        let batches = &self.state.waste_batches;
        match batches.last() {
            Some(&top) if batches.iter().map(|&b| usize::from(b)).sum::<usize>() == len => {
                usize::from(top)
            }
            _ => len.min(draw),
        }
    }

    /// Keep `waste_batches` equal to what the waste's history says: a draw adds a
    /// batch, a played card shrinks the top one, a recycle empties them.
    fn track_waste_batches(&mut self, before: &Snapshot) {
        if self.spec.stock.is_none_or(|p| p.draw <= 1) {
            return;
        }
        let Some(waste) = self.spec.first_of(ZoneRole::Waste) else {
            return;
        };
        let (was, now) = (
            before.zones[waste.index()].len(),
            self.state.zones[waste.index()].len(),
        );
        let batches = &mut self.state.waste_batches;
        match now.cmp(&was) {
            Ordering::Greater => {
                // A draw, or anything else that put cards on the waste, is one batch.
                batches.push((now - was) as u8);
            }
            Ordering::Less => {
                let mut left = was - now;
                while left > 0 {
                    match batches.last_mut() {
                        Some(top) if usize::from(*top) > left => {
                            *top -= left as u8;
                            left = 0;
                        }
                        Some(top) => {
                            left -= usize::from(*top);
                            batches.pop();
                        }
                        None => break,
                    }
                }
                if now == 0 {
                    batches.clear();
                }
            }
            Ordering::Equal => {}
        }
    }

    pub fn spec(&self) -> &GameSpec {
        &self.spec
    }
    pub fn seed(&self) -> u64 {
        self.seed
    }
    pub fn deal_id(&self) -> DealId {
        self.spec.deal_id(self.seed)
    }
    pub fn zone(&self, id: ZoneId) -> &[CardState] {
        self.state.zones.get(id.index()).map_or(&[], Vec::as_slice)
    }
    pub fn redeals_used(&self) -> u8 {
        self.state.redeals_used
    }

    fn role(&self, id: ZoneId) -> Option<ZoneRole> {
        self.spec.zones.get(id.index()).map(|z| z.role)
    }

    fn rule_for(&self, from: ZoneRole, to: ZoneRole) -> Option<&MoveRule> {
        self.spec
            .rules
            .iter()
            .find(|r| r.from == from && r.to == to)
    }

    fn check_draw(&self) -> Result<(), IllegalMove> {
        let policy = self.spec.stock.ok_or(IllegalMove::NoStock)?;
        let stock = self
            .spec
            .first_of(ZoneRole::Stock)
            .ok_or(IllegalMove::NoStock)?;
        let waste = self
            .spec
            .first_of(ZoneRole::Waste)
            .ok_or(IllegalMove::NoStock)?;
        let draw = usize::from(policy.draw).min(self.zone(stock).len());
        if draw > 0 {
            if self.spec.zones[waste.index()]
                .capacity
                .is_some_and(|room| self.zone(waste).len() + draw > usize::from(room))
            {
                return Err(IllegalMove::DoesNotFit);
            }
            return Ok(());
        }
        if self.zone(waste).is_empty() {
            return Err(IllegalMove::Empty);
        }
        match policy.redeals {
            Redeals::Limited(n) if self.state.redeals_used >= n => Err(IllegalMove::NoRedeals),
            _ => Ok(()),
        }
    }

    /// A zone's top card can be played unless covering zones still hold cards.
    fn playable_top(&self, id: ZoneId) -> Option<Card> {
        let spec = self.spec.zones.get(id.index())?;
        if spec.blocked_by.iter().any(|&b| !self.zone(b).is_empty()) {
            return None;
        }
        self.zone(id).last().map(|c| c.card)
    }

    fn check_remove(&self, zones: &[ZoneId]) -> Result<(), IllegalMove> {
        let rule = self.spec.pair.as_ref().ok_or(IllegalMove::NoRule)?;
        let mut cards = Vec::new();
        for &z in zones {
            let role = self.role(z).ok_or(IllegalMove::UnknownZone)?;
            if !rule.from.contains(&role) {
                return Err(IllegalMove::NoRule);
            }
            if !self.zone(z).last().is_some_and(|card| card.face_up) {
                return Err(IllegalMove::NotPlayable);
            }
            cards.push(self.playable_top(z).ok_or(IllegalMove::NotPlayable)?);
        }
        let ok = match cards[..] {
            [a] => match rule.single {
                SingleRemoval::Never => false,
                SingleRemoval::Rank(rank) => a.rank == rank,
                SingleRemoval::Dominated { ace_high } => {
                    let source = zones[0];
                    let rank = |card: Card| {
                        if ace_high && card.rank == Rank::Ace {
                            14
                        } else {
                            card.rank.value()
                        }
                    };
                    self.zone(source).last().is_some_and(|card| card.face_up)
                        && self.spec.zones.iter().enumerate().any(|(i, zone)| {
                            let other = ZoneId(i as u16);
                            other != source
                                && rule.from.contains(&zone.role)
                                && self.zone(other).last().is_some_and(|card| card.face_up)
                                && self
                                    .playable_top(other)
                                    .is_some_and(|b| a.suit == b.suit && rank(a) < rank(b))
                        })
                }
            },
            [a, b] => {
                if zones[0] == zones[1] {
                    return Err(IllegalMove::SameZone);
                }
                let matches = match rule.matching {
                    PairMatch::Never | PairMatch::Group(_) => false,
                    PairMatch::Sum(sum) => a.rank.value() + b.rank.value() == sum,
                    PairMatch::EqualRank => a.rank == b.rank,
                    PairMatch::SameSuitNonAce => {
                        a.suit == b.suit && a.rank != Rank::Ace && b.rank != Rank::Ace
                    }
                };
                let reaches = match rule.reach {
                    PairReach::Any => true,
                    PairReach::RowOrColumn => {
                        let (ax, ay) = self.spec.zones[zones[0].index()].grid;
                        let (bx, by) = self.spec.zones[zones[1].index()].grid;
                        ax == bx || ay == by
                    }
                    PairReach::Neighbors { diagonal } => {
                        let (ax, ay) = self.spec.zones[zones[0].index()].grid;
                        let (bx, by) = self.spec.zones[zones[1].index()].grid;
                        let (dx, dy) = (ax.abs_diff(bx), ay.abs_diff(by));
                        if diagonal {
                            dx <= 1 && dy <= 1 && (dx != 0 || dy != 0)
                        } else {
                            (dx == 1 && dy == 0) || (dx == 0 && dy == 1)
                        }
                    }
                };
                matches && reaches
            }
            _ => false,
        };
        if ok {
            Ok(())
        } else {
            Err(IllegalMove::DoesNotFit)
        }
    }

    /// The group picker may only consult the current visible slot.
    pub fn can_pick_group(&self, zone: ZoneId) -> bool {
        self.spec.group_rule().is_some() && self.group_rank(zone).is_some()
    }

    fn group_rank(&self, zone: ZoneId) -> Option<Rank> {
        if self.role(zone) != Some(ZoneRole::Tableau)
            || !self.zone(zone).last().is_some_and(|card| card.face_up)
        {
            return None;
        }
        self.playable_top(zone).map(|card| card.rank)
    }

    fn check_group(&self, slots: GroupSlots) -> Result<(), IllegalMove> {
        let rule = self.spec.group_rule().ok_or(IllegalMove::NoRule)?;
        let ranks: Option<Vec<_>> = slots
            .as_slice()
            .iter()
            .map(|&zone| self.group_rank(zone))
            .collect();
        if rule.accepts(&ranks.ok_or(IllegalMove::NotPlayable)?) {
            Ok(())
        } else {
            Err(IllegalMove::DoesNotFit)
        }
    }

    fn group_actions(&self, rule: GroupRule, out: &mut Vec<Action>) {
        fn visit(
            rule: GroupRule,
            cards: &[(ZoneId, Rank)],
            zones: &mut Vec<ZoneId>,
            ranks: &mut Vec<Rank>,
            out: &mut Vec<Action>,
        ) {
            if rule.accepts(ranks) {
                out.push(Action::RemoveGroup(
                    GroupSlots::new(zones).expect("ordered legal group"),
                ));
            }
            if rule.can_extend(ranks) {
                for (i, &(zone, rank)) in cards.iter().enumerate() {
                    zones.push(zone);
                    ranks.push(rank);
                    visit(rule, &cards[i + 1..], zones, ranks, out);
                    ranks.pop();
                    zones.pop();
                }
            }
        }
        let visible: Vec<_> = self
            .spec
            .zones_of(ZoneRole::Tableau)
            .into_iter()
            .filter_map(|zone| Some((zone, self.group_rank(zone)?)))
            .collect();
        visit(rule, &visible, &mut Vec::new(), &mut Vec::new(), out);
    }

    /// Whether the top `count` cards of `from` could be picked up: playable,
    /// face up, forming a run under some rule that leaves the zone.
    pub fn can_lift(&self, from: ZoneId, count: usize) -> bool {
        let Some(role) = self.role(from) else {
            return false;
        };
        let pile = self.zone(from);
        if count == 0 || count > pile.len() || self.playable_top(from).is_none() {
            return false;
        }
        if role == ZoneRole::Reserve {
            if let Some(home) = self.spec.indicator_home(from) {
                return count == 1 && self.check_move(from, 1, home).is_ok();
            }
        }
        if self.spec.gap_redeals().is_some() {
            return role == ZoneRole::Tableau && count == 1 && pile[0].face_up;
        }
        let run = &pile[pile.len() - count..];
        run.iter().all(|c| c.face_up)
            && self
                .spec
                .rules
                .iter()
                .filter(|r| r.from == role)
                .any(|rule| {
                    let size_ok = match rule.max_run {
                        MaxRun::One | MaxRun::OneWithEmptyBuffers | MaxRun::OneWithZoneBuffers => {
                            count == 1
                        }
                        MaxRun::WholePile => count == pile.len(),
                        MaxRun::FreeCellsOnly => count <= self.empty_cell_count() + 1,
                        MaxRun::Unlimited
                        | MaxRun::UnlimitedWithEmptyBuffers
                        | MaxRun::FreeCells => true,
                    };
                    size_ok
                        && (rule.max_run == MaxRun::WholePile
                            || run.windows(2).all(|p| rule.run.holds(p[1].card, p[0].card)))
                })
    }

    /// Match a visible linked run and split it into ordinary legal units.
    fn buffered_chunks(&self, from: ZoneId, count: usize) -> Option<Vec<u8>> {
        let rule = self.rule_for(ZoneRole::Tableau, ZoneRole::Tableau)?;
        let singles = match rule.max_run {
            MaxRun::OneWithEmptyBuffers | MaxRun::OneWithZoneBuffers
                if matches!(
                    rule.onto.rank,
                    RankStep::Descending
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
                    RankStep::Descending | RankStep::DescendingWrap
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
            if !run
                .windows(2)
                .all(|pair| rule.onto.holds(pair[1].card, pair[0].card))
            {
                return None;
            }
            return Some(vec![1; count]);
        }
        let mut chunks = vec![1];
        for pair in run.windows(2) {
            // A packet follows its ordinary run link; restoring a distinct
            // packet follows the ordinary landing link. Both preserve rank
            // direction, including the wrap in an explicitly opted-in game.
            if rule.run.holds(pair[1].card, pair[0].card) {
                *chunks.last_mut().expect("one chunk") += 1;
            } else if rule.onto.holds(pair[1].card, pair[0].card) {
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
    fn empty_buffer_plan(&self, to: Option<ZoneId>, chunks: &[u8]) -> Option<Vec<(ZoneId, u8)>> {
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

    fn proof_position(&self) -> Self {
        Self {
            spec: Arc::clone(&self.spec),
            seed: self.seed,
            initial_foundation_base: self.initial_foundation_base,
            state: self.state.clone(),
            history: crate::History::new(),
        }
    }

    fn shift_cards(&mut self, from: ZoneId, count: u8, to: ZoneId, events: &mut Events) {
        let zones = &mut self.state.zones;
        let at = zones[from.index()].len() - usize::from(count);
        let run: Vec<_> = zones[from.index()].drain(at..).collect();
        zones[to.index()].extend(run);
        events.push(Event::CardsMoved { from, to, count });
        self.flip_top(from, events);
        self.flip_uncovered(events);
    }

    fn compound_move(
        &self,
        from: ZoneId,
        count: u8,
        to: ZoneId,
    ) -> Result<(Snapshot, Events), IllegalMove> {
        if self.role(to) != Some(ZoneRole::Tableau) || from == to {
            return Err(IllegalMove::NoRule);
        }
        let chunks = self
            .buffered_chunks(from, usize::from(count))
            .ok_or(IllegalMove::BrokenRun)?;
        let (bottom, rest) = chunks.split_first().expect("at least two chunks");
        let parked = self
            .empty_buffer_plan(Some(to), rest)
            .ok_or(IllegalMove::RunTooLong)?;

        // Stable, bounded choreography: park one top chunk per initial empty
        // column, place the bottom chunk, then restore in reverse parking order.
        // Refuse rather than search occupied/alternate columns. Only the
        // original source may turn a card before the last step, exactly when
        // its selected bottom card leaves. Neither staging nor replay uses it.
        let exposed_index = (self.zone(from).len() - usize::from(count))
            .checked_sub(1)
            .filter(|&index| self.spec.flip_exposed && !self.zone(from)[index].face_up);
        let mut proof = self.proof_position();
        let steps = parked
            .iter()
            .map(|&(buffer, count)| (from, count, buffer))
            .chain(std::iter::once((from, *bottom, to)))
            .chain(
                parked
                    .iter()
                    .rev()
                    .map(|&(buffer, count)| (buffer, count, to)),
            );
        let last = 2 * rest.len();
        for (i, (from, count, to)) in steps.enumerate() {
            let events = proof.apply(Action::Move { from, count, to })?;
            if i != last {
                let moved = Event::CardsMoved { from, to, count };
                let expected_flip = exposed_index.filter(|_| i == rest.len());
                let matches_proof = if let Some(index) = expected_flip {
                    events.as_slice()
                        == [
                            moved,
                            Event::CardFlipped {
                                zone: from,
                                index: index as u16,
                                face_up: true,
                            },
                        ]
                } else {
                    events.as_slice() == [moved]
                };
                if !matches_proof {
                    return Err(IllegalMove::NotPlayable);
                }
            }
        }

        // Project what the desktop will display: one net move, with the
        // ordinary settlement machinery, checked against the exact proof.
        let mut atomic = self.proof_position();
        let mut events = Events::new();
        atomic.shift_cards(from, count, to, &mut events);
        atomic.settle(&mut events);
        atomic.refill(&mut events);
        atomic.track_waste_batches(&self.state);
        if atomic.state != proof.state {
            return Err(IllegalMove::NotPlayable);
        }
        if atomic.is_won() {
            events.push(Event::Won);
        }
        Ok((atomic.state, events))
    }

    fn deal_row_plan(&self) -> Result<(ZoneId, Vec<ZoneId>), IllegalMove> {
        let rule = self.spec.deal_row.ok_or(IllegalMove::NoStock)?;
        let stock = self
            .spec
            .first_of(ZoneRole::Stock)
            .ok_or(IllegalMove::NoStock)?;
        let remaining = self.zone(stock).len();
        if remaining == 0 {
            return Err(IllegalMove::Empty);
        }
        let mut targets = self.spec.zones_of(rule.to);
        if rule.width == DealRowWidth::OccupiedOnly {
            let first = targets.first().copied();
            targets.retain(|&zone| !self.zone(zone).is_empty());
            if targets.is_empty() {
                targets.extend(first);
            }
        }
        if let DealRowWidth::DivertFinalPartial { to } = rule.width {
            if remaining < targets.len() {
                let alternate = self.spec.zones_of(to);
                if remaining != alternate.len() {
                    return Err(IllegalMove::CountOutOfRange);
                }
                if alternate.iter().any(|&zone| !self.zone(zone).is_empty()) {
                    return Err(IllegalMove::DoesNotFit);
                }
                return Ok((stock, alternate));
            }
        }
        let count = rule
            .width
            .count(remaining, targets.len())
            .ok_or(IllegalMove::Empty)?;
        if rule.require_no_empty && targets.iter().any(|&t| self.zone(t).is_empty()) {
            return Err(IllegalMove::BlockedByEmptyZone);
        }
        targets.truncate(count);
        Ok((stock, targets))
    }

    fn compaction_plan(&self) -> Result<(ZoneId, Vec<ZoneId>), IllegalMove> {
        let rule = self.spec.compaction.ok_or(IllegalMove::NoRule)?;
        let stock = self
            .spec
            .first_of(ZoneRole::Stock)
            .ok_or(IllegalMove::NoStock)?;
        let slots = self.spec.zones_of(rule.to);
        let mut hole = false;
        for &zone in &slots {
            if self.zone(zone).is_empty() {
                hole = true;
            } else if hole {
                return Ok((stock, slots));
            }
        }
        if hole && !self.zone(stock).is_empty() {
            Ok((stock, slots))
        } else {
            Err(IllegalMove::NothingToFill)
        }
    }

    fn fill(&mut self, stock: ZoneId, slots: Vec<ZoneId>, events: &mut Events) {
        let piles = &mut self.state.zones;
        let mut next = 0;
        for &from in &slots {
            if piles[from.index()].is_empty() {
                continue;
            }
            let to = slots[next];
            if from != to {
                let card = piles[from.index()]
                    .pop()
                    .expect("occupied single-card slot");
                piles[to.index()].push(card);
                events.push(Event::CardsMoved { from, to, count: 1 });
            }
            next += 1;
        }
        for &to in &slots[next..] {
            let Some(mut card) = piles[stock.index()].pop() else {
                break;
            };
            card.face_up = true;
            piles[to.index()].push(card);
            events.push(Event::CardsMoved {
                from: stock,
                to,
                count: 1,
            });
        }
    }

    /// Collect finished runs and expose the cards beneath them, to a fixpoint.
    fn settle(&mut self, events: &mut Events) {
        let Some(rule) = self.spec.collect else {
            return;
        };
        let len = rule.len as usize;
        for from in self.spec.zones_of(rule.from) {
            loop {
                let pile = &self.state.zones[from.index()];
                let Some(start) = pile.len().checked_sub(len) else {
                    break;
                };
                let run = &pile[start..];
                if !run.iter().all(|c| c.face_up)
                    || !run
                        .windows(2)
                        .all(|p| rule.link.holds(p[1].card, p[0].card))
                {
                    break;
                }
                let Some(to) = self
                    .spec
                    .zones_of(rule.to)
                    .into_iter()
                    .find(|&t| self.state.zones[t.index()].is_empty())
                else {
                    break;
                };
                let run: Vec<_> = self.state.zones[from.index()].drain(start..).collect();
                self.state.zones[to.index()].extend(run);
                events.push(Event::CardsMoved {
                    from,
                    to,
                    count: rule.len,
                });
                events.push(Event::RunCompleted {
                    from,
                    to,
                    count: rule.len,
                });
                self.flip_top(from, events);
            }
        }
    }

    /// Turn up the top card of every covered zone whose covering zones are now all empty.
    fn flip_uncovered(&mut self, events: &mut Events) {
        if !self.spec.flip_exposed {
            return;
        }
        for (i, spec) in self.spec.zones.iter().enumerate() {
            if spec.blocked_by.is_empty()
                || spec
                    .blocked_by
                    .iter()
                    .any(|&b| !self.state.zones[b.index()].is_empty())
            {
                continue;
            }
            let pile = &mut self.state.zones[i];
            if let Some(top) = pile.last_mut() {
                if !top.face_up {
                    top.face_up = true;
                    events.push(Event::CardFlipped {
                        zone: ZoneId(i as u16),
                        index: (pile.len() - 1) as u16,
                        face_up: true,
                    });
                }
            }
        }
    }

    fn flip_top(&mut self, zone: ZoneId, events: &mut Events) {
        if !self.spec.flip_exposed {
            return;
        }
        let pile = &mut self.state.zones[zone.index()];
        if let Some(top) = pile.last_mut() {
            if !top.face_up {
                top.face_up = true;
                events.push(Event::CardFlipped {
                    zone,
                    index: (pile.len() - 1) as u16,
                    face_up: true,
                });
            }
        }
    }

    /// Clock still has a face-down active card, without resolving its rank.
    pub fn clock_can_turn(&self) -> bool {
        self.spec.clock.is_some()
            && self
                .state
                .active
                .is_some_and(|active| self.zone(active).last().is_some_and(|card| !card.face_up))
    }

    /// Resolve just the card being turned, shared by manual and automatic play.
    pub(super) fn clock_turn(&self) -> Option<Action> {
        let clock = self.spec.clock?;
        let from = self.state.active?;
        let card = self.zone(from).last().filter(|card| !card.face_up)?;
        let to = *self
            .spec
            .zones_of(clock.role)
            .get(usize::from(card.card.rank.value()) - 1)?;
        let action = Action::Move { from, count: 1, to };
        self.can_apply(action).then_some(action)
    }

    /// Clock play: the active zone's face-down top card goes under its rank's zone.
    fn check_clock(
        &self,
        clock: ClockRule,
        from: ZoneId,
        count: u8,
        to: ZoneId,
    ) -> Result<(), IllegalMove> {
        let zones = self.spec.zones_of(clock.role);
        if !zones.contains(&from) || !zones.contains(&to) {
            return Err(IllegalMove::NoRule);
        }
        if count != 1 {
            return Err(IllegalMove::RunTooLong);
        }
        if self.state.active != Some(from) {
            return Err(IllegalMove::NotPlayable);
        }
        let top = self.zone(from).last().ok_or(IllegalMove::Empty)?;
        if top.face_up {
            return Err(IllegalMove::NotPlayable);
        }
        if zones.get(usize::from(top.card.rank.value()) - 1) == Some(&to) {
            Ok(())
        } else {
            Err(IllegalMove::DoesNotFit)
        }
    }

    fn check_move(&self, from: ZoneId, count: u8, to: ZoneId) -> Result<(), IllegalMove> {
        if self.spec.gap_redeals().is_some() {
            if self.role(from) != Some(ZoneRole::Tableau)
                || self.role(to) != Some(ZoneRole::Tableau)
            {
                return Err(IllegalMove::NoRule);
            }
            if from == to {
                return Err(IllegalMove::SameZone);
            }
            if count != 1 {
                return Err(IllegalMove::CountOutOfRange);
            }
            let target = self.gap_requirement(to).ok_or(IllegalMove::DoesNotFit)?;
            let card = self.zone(from).first().ok_or(IllegalMove::Empty)?.card;
            return if target.0 == card.rank.value() && target.1.is_none_or(|suit| suit == card.suit)
            {
                Ok(())
            } else {
                Err(IllegalMove::DoesNotFit)
            };
        }
        if let Some(clock) = self.spec.clock {
            return self.check_clock(clock, from, count, to);
        }
        let from_role = self.role(from).ok_or(IllegalMove::UnknownZone)?;
        if self.spec.zones[from.index()]
            .blocked_by
            .iter()
            .any(|&b| !self.zone(b).is_empty())
        {
            return Err(IllegalMove::NotPlayable);
        }
        let to_role = self.role(to).ok_or(IllegalMove::UnknownZone)?;
        if from == to {
            return Err(IllegalMove::SameZone);
        }
        let pile = self.zone(from);
        if pile.is_empty() {
            return Err(IllegalMove::Empty);
        }
        let count = count as usize;
        if count == 0 || count > pile.len() {
            return Err(IllegalMove::CountOutOfRange);
        }
        let run = &pile[pile.len() - count..];
        if run.iter().any(|c| !c.face_up) {
            return Err(IllegalMove::FaceDown);
        }
        let rule = self
            .rule_for(from_role, to_role)
            .ok_or(IllegalMove::NoRule)?;
        if let Some(reach) = &self.spec.reach {
            if reach.role == from_role && reach.role == to_role {
                let filled: Vec<ZoneId> = self
                    .spec
                    .zones_of(reach.role)
                    .into_iter()
                    .filter(|&z| !self.zone(z).is_empty())
                    .collect();
                let at = filled.iter().position(|&z| z == from);
                let ok = at.is_some_and(|i| {
                    reach.offsets.iter().any(|&k| {
                        i.checked_sub(usize::from(k)).and_then(|j| filled.get(j)) == Some(&to)
                    })
                });
                if !ok {
                    return Err(IllegalMove::NotPlayable);
                }
            }
        }
        let cap = match rule.max_run {
            MaxRun::One | MaxRun::OneWithEmptyBuffers | MaxRun::OneWithZoneBuffers => 1,
            MaxRun::Unlimited | MaxRun::UnlimitedWithEmptyBuffers => usize::MAX,
            MaxRun::FreeCells => self.free_cell_capacity(to),
            MaxRun::FreeCellsOnly => self.empty_cell_count() + 1,
            MaxRun::WholePile if count != pile.len() => return Err(IllegalMove::CountOutOfRange),
            MaxRun::WholePile => usize::MAX,
        };
        if count > cap {
            return Err(IllegalMove::RunTooLong);
        }
        let whole = rule.max_run == MaxRun::WholePile;
        if !whole && !run.windows(2).all(|p| rule.run.holds(p[1].card, p[0].card)) {
            return Err(IllegalMove::BrokenRun);
        }
        // A whole pile is matched by the card on top of it, not the one underneath.
        let base = if whole {
            run[run.len() - 1].card
        } else {
            run[0].card
        };
        self.check_landing(from, base, count, to, rule)
    }

    /// The immutable rank selected by the opening deal, when this rule is used.
    pub fn initial_foundation_base(&self) -> Option<Rank> {
        self.initial_foundation_base
    }

    /// The rank immediately after a visible indicator for an empty paired home.
    pub fn indicator_start_rank(&self, home: ZoneId) -> Option<Rank> {
        let marker = self
            .spec
            .zones
            .get(home.index())?
            .foundation_indicator?
            .source;
        let card = self.zone(marker).first()?;
        card.face_up
            .then(|| Rank::ALL[usize::from(card.card.rank.value()) % Rank::ALL.len()])
    }

    fn check_landing(
        &self,
        from: ZoneId,
        base: Card,
        count: usize,
        to: ZoneId,
        rule: &MoveRule,
    ) -> Result<(), IllegalMove> {
        if let Some(suit) = self.spec.zones[to.index()].fixed_suit {
            if base.suit != suit {
                return Err(IllegalMove::DoesNotFit);
            }
        }
        let dest_spec = &self.spec.zones[to.index()];
        if let Some(marker) = dest_spec.foundation_indicator {
            let correct_source = if self.zone(to).len() == 12 {
                from == marker.source
            } else {
                rule.from == ZoneRole::Tableau
            };
            if count != 1 || !correct_source {
                return Err(IllegalMove::NotPlayable);
            }
        } else if rule.from == ZoneRole::Reserve && self.spec.indicator_home(from).is_some() {
            return Err(IllegalMove::NotPlayable);
        }
        let room = dest_spec.capacity;
        if room.is_some_and(|c| self.zone(to).len() + count > c as usize) {
            return Err(IllegalMove::DoesNotFit);
        }
        if let Some(copies) = dest_spec.rank_groups {
            let rank = self.zone(to).len() / usize::from(copies.get()) + 1;
            return if count == 1 && usize::from(base.rank.value()) == rank {
                Ok(())
            } else {
                Err(IllegalMove::DoesNotFit)
            };
        }
        let fits = match self.zone(to).last() {
            None if dest_spec.foundation_indicator.is_some() => {
                self.indicator_start_rank(to) == Some(base.rank)
            }
            None => match dest_spec.empty_override.unwrap_or(rule.empty) {
                EmptyAccepts::Rank(r) => base.rank == r,
                EmptyAccepts::FoundationBase => {
                    self.foundation_base().is_some_and(|r| base.rank == r)
                }
                EmptyAccepts::SharedFoundationBase => self
                    .spec
                    .zones_of(ZoneRole::Foundation)
                    .iter()
                    .find_map(|&home| self.zone(home).first())
                    .is_none_or(|first| first.card.rank == base.rank),
                EmptyAccepts::InitialFoundationBase => {
                    self.initial_foundation_base() == Some(base.rank)
                }
                EmptyAccepts::Any => true,
                EmptyAccepts::None => false,
            },
            Some(top) => {
                top.face_up
                    && dest_spec
                        .onto_override
                        .unwrap_or(rule.onto)
                        .holds(base, top.card)
            }
        };
        if fits {
            Ok(())
        } else {
            Err(IllegalMove::DoesNotFit)
        }
    }

    fn check_turn_last_reserve(&self, zone: ZoneId) -> Result<(), IllegalMove> {
        let pile = self
            .spec
            .zones
            .get(zone.index())
            .ok_or(IllegalMove::UnknownZone)?;
        if !pile.manual_last_reveal {
            return Err(IllegalMove::NoRule);
        }
        match self.zone(zone) {
            [card] if !card.face_up => Ok(()),
            _ => Err(IllegalMove::NotPlayable),
        }
    }

    /// Whether a still-available draw can pick this specific buried card.
    pub fn can_extract_buried(&self, from: ZoneId, index: u16) -> bool {
        self.remaining_buried_draw()
            && self.role(from) == Some(ZoneRole::Tableau)
            && self.spec.zones[from.index()]
                .blocked_by
                .iter()
                .all(|&blocker| self.zone(blocker).is_empty())
            && usize::from(index) + 1 < self.zone(from).len()
            && self.zone(from)[usize::from(index)].face_up
    }

    pub fn remaining_buried_draw(&self) -> bool {
        self.spec.allows_buried_draw() && !self.state.buried_draw_used
    }

    fn check_extract_buried(
        &self,
        from: ZoneId,
        index: u16,
        to: ZoneId,
    ) -> Result<(), IllegalMove> {
        if !self.can_extract_buried(from, index) {
            return Err(IllegalMove::NotPlayable);
        }
        let role = self.role(to).ok_or(IllegalMove::UnknownZone)?;
        if from == to {
            return Err(IllegalMove::SameZone);
        }
        if !matches!(role, ZoneRole::Tableau | ZoneRole::Foundation) {
            return Err(IllegalMove::NoRule);
        }
        let rule = self
            .rule_for(ZoneRole::Tableau, role)
            .filter(|rule| rule.max_run == MaxRun::One)
            .ok_or(IllegalMove::NoRule)?;
        let card = self.zone(from)[usize::from(index)].card;
        self.check_landing(from, card, 1, to, rule)
    }

    /// The rank every foundation starts on: that of the first foundation's bottom card.
    fn foundation_base(&self) -> Option<Rank> {
        let first = self.spec.first_of(ZoneRole::Foundation)?;
        self.zone(first).first().map(|c| c.card.rank)
    }

    /// Fill each empty target zone from the first nonempty source zone.
    fn refill(&mut self, events: &mut Events) {
        let Some(rule) = self.spec.refill else {
            return;
        };
        for to in self.spec.zones_of(rule.to) {
            if !self.state.zones[to.index()].is_empty() {
                continue;
            }
            let Some(from) = self
                .spec
                .zones_of(rule.from)
                .into_iter()
                .chain(
                    rule.fallback
                        .into_iter()
                        .flat_map(|role| self.spec.zones_of(role)),
                )
                .find(|&z| !self.state.zones[z.index()].is_empty())
            else {
                return;
            };
            let mut card = self.state.zones[from.index()].pop().expect("nonempty");
            card.face_up = true;
            self.state.zones[to.index()].push(card);
            events.push(Event::CardsMoved { from, to, count: 1 });
            // Refilling reveals the dealt card, never the next draw.
            let source = &self.spec.zones[from.index()];
            if source.role != ZoneRole::Stock && !source.manual_last_reveal {
                self.flip_top(from, events);
            }
        }
    }

    fn empty_cell_count(&self) -> usize {
        self.spec
            .zones
            .iter()
            .enumerate()
            .filter(|(index, zone)| {
                zone.role == ZoneRole::Cell && self.state.zones[*index].is_empty()
            })
            .count()
    }

    /// Longest run movable to `target` with the empty cells and spare empty zones of its role.
    fn free_cell_capacity(&self, target: ZoneId) -> usize {
        let empty = |id: ZoneId| self.zone(id).is_empty();
        let role = self.spec.zones[target.index()].role;
        let spare = self
            .spec
            .zones_of(role)
            .into_iter()
            .filter(|&z| z != target && empty(z))
            .count();
        (self.empty_cell_count() + 1) << spare.min(32)
    }

    pub fn is_stuck(&self) -> bool {
        if self.is_won() {
            return false;
        }
        let actions = self.legal_actions();
        if actions.is_empty() {
            return true;
        }
        if actions != [Action::Draw]
            || !self
                .spec
                .stock
                .is_some_and(|p| p.redeals == Redeals::Unlimited)
        {
            return false;
        }
        let Some(stock) = self.spec.first_of(ZoneRole::Stock) else {
            return false;
        };
        let mut probe = Self {
            spec: self.spec.clone(),
            seed: self.seed,
            initial_foundation_base: self.initial_foundation_base,
            state: self.state.clone(),
            history: crate::History::new(),
        };
        let mut recycled = false;
        loop {
            if probe.zone(stock).is_empty() {
                if recycled {
                    return true;
                }
                recycled = true;
            }
            if probe.apply(Action::Draw).is_err() || probe.legal_actions() != [Action::Draw] {
                return false;
            }
        }
    }
    /// The empty destination's required rank, and its suit except at a row's left edge.
    fn gap_requirement(&self, to: ZoneId) -> Option<(u8, Option<Suit>)> {
        if !self.zone(to).is_empty() {
            return None;
        }
        if to.index().is_multiple_of(13) {
            return Some((2, None));
        }
        let left = self.zone(ZoneId(to.0 - 1)).first()?.card;
        (left.rank != Rank::King).then_some((left.rank.value() + 1, Some(left.suit)))
    }

    fn gap_moves(&self) -> Vec<Action> {
        let mut out = Vec::new();
        for to in (0..52).map(ZoneId) {
            let Some((rank, suit)) = self.gap_requirement(to) else {
                continue;
            };
            for from in (0..52).map(ZoneId) {
                if self.zone(from).first().is_some_and(|c| {
                    c.card.rank.value() == rank && suit.is_none_or(|s| s == c.card.suit)
                }) {
                    out.push(Action::Move { from, count: 1, to });
                }
            }
        }
        out
    }

    /// Keep only the left-anchored suited prefix of each row.
    pub(super) fn gap_prefix(&self, row: usize) -> usize {
        let cards = &self.state.zones[row * 13..(row + 1) * 13];
        let suit = cards[0].first().map(|c| c.card.suit);
        cards
            .iter()
            .take(12)
            .enumerate()
            .take_while(|(i, slot)| {
                slot.first().is_some_and(|c| {
                    Some(c.card.suit) == suit && usize::from(c.card.rank.value()) == i + 2
                })
            })
            .count()
    }

    fn check_redeal(&self) -> Result<(), IllegalMove> {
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

    fn redeal_gap_rows(&mut self) {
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

    fn redeal_fans(&mut self, batch: usize) {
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

    fn ordered_fans_change(&self, batch: usize) -> bool {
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

    fn redeal_ordered_fans(&mut self, batch: usize) {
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

    fn actions_without_redeal(&self) -> Vec<Action> {
        if self.spec.gap_redeals().is_some() {
            return self.gap_moves();
        }
        let mut out = Vec::new();
        if self.check_draw().is_ok() {
            out.push(Action::Draw);
        }
        if let Some(rule) = self.spec.group_rule() {
            self.group_actions(rule, &mut out);
        } else if self.spec.pair.is_some() {
            let n = self.spec.zones.len() as u16;
            for a in (0..n).map(ZoneId) {
                if self.check_remove(&[a]).is_ok() {
                    out.push(Action::Remove(a));
                }
                if self
                    .spec
                    .pair
                    .as_ref()
                    .is_some_and(|rule| rule.matching == PairMatch::Never)
                {
                    continue;
                }
                for b in (a.0 + 1..n).map(ZoneId) {
                    if self.check_remove(&[a, b]).is_ok() {
                        out.push(Action::Pair(a, b));
                    }
                }
            }
        }
        if self.spec.has_manual_fill() && self.compaction_plan().is_ok() {
            out.push(Action::Fill);
        }
        if self.deal_row_plan().is_ok() {
            out.push(Action::DealRow);
        }
        let n = self.spec.zones.len() as u16;
        if self.spec.clock.is_some() {
            out.extend(self.clock_turn());
            return out;
        }
        for from in (0..n).map(ZoneId) {
            let pile = self.zone(from);
            for count in 1..=pile.len().min(u8::MAX as usize) {
                if !pile[pile.len() - count].face_up {
                    break;
                }
                for to in (0..n).map(ZoneId) {
                    if self.check_move(from, count as u8, to).is_ok() {
                        out.push(Action::Move {
                            from,
                            count: count as u8,
                            to,
                        });
                    }
                }
            }
        }
        out
    }

    pub fn is_won(&self) -> bool {
        match self.spec.win {
            WinRule::ZonesEmpty(role) => self
                .spec
                .zones
                .iter()
                .zip(&self.state.zones)
                .all(|(z, cards)| z.role != role || cards.is_empty()),
            WinRule::SuitedGapRows { .. } => (0..4).all(|row| {
                self.gap_prefix(row) == 12 && self.state.zones[row * 13 + 12].is_empty()
            }),
            WinRule::AllFaceUp => self.state.zones.iter().flatten().all(|c| c.face_up),
            WinRule::OnePile(role) => {
                let filled = self
                    .spec
                    .zones
                    .iter()
                    .zip(&self.state.zones)
                    .filter(|(z, cards)| z.role == role && !cards.is_empty())
                    .count();
                filled == 1
            }
            WinRule::CountIn { role, count } => {
                self.spec
                    .zones
                    .iter()
                    .zip(&self.state.zones)
                    .filter(|(z, _)| z.role == role)
                    .map(|(_, cards)| cards.len())
                    .sum::<usize>()
                    == usize::from(count)
            }
            WinRule::AllCardsIn(role) => {
                let total: usize = self.state.zones.iter().map(Vec::len).sum();
                let home: usize = self
                    .spec
                    .zones
                    .iter()
                    .zip(&self.state.zones)
                    .filter(|(z, _)| z.role == role)
                    .map(|(_, cards)| cards.len())
                    .sum();
                total > 0 && home == total
            }
        }
    }
}

impl Game for RuleGame {
    fn view(&self) -> View<'_> {
        View {
            zones: self
                .spec
                .zones
                .iter()
                .zip(&self.state.zones)
                .enumerate()
                .map(|(i, (z, cards))| ZoneView {
                    id: ZoneId(i as u16),
                    name: &z.name,
                    role: z.role,
                    layout: z.layout,
                    grid: z.grid,
                    cards,
                })
                .collect(),
        }
    }

    fn legal_actions(&self) -> Vec<Action> {
        if self.is_won() {
            return Vec::new();
        }
        let mut out = self.actions_without_redeal();
        for zone in self.spec.zones_of(ZoneRole::Reserve) {
            if self.check_turn_last_reserve(zone).is_ok() {
                out.push(Action::TurnLastReserve(zone));
            }
        }
        if self
            .spec
            .ordered_fans()
            .is_some_and(|batch| self.ordered_fans_change(usize::from(batch)))
            || (out.is_empty()
                && self
                    .spec
                    .manual_redeal_limit()
                    .is_some_and(|limit| self.state.redeals_used < limit))
        {
            out.push(Action::Redeal);
        }
        // The optional privilege is not an ordinary move and never blocks a redeal.
        if self.remaining_buried_draw() {
            let fans = self.spec.zones_of(ZoneRole::Tableau);
            let homes = self.spec.zones_of(ZoneRole::Foundation);
            for &from in &fans {
                for index in 0..self.zone(from).len().saturating_sub(1) {
                    let index = index as u16;
                    for &to in fans.iter().chain(&homes) {
                        if self.check_extract_buried(from, index, to).is_ok() {
                            out.push(Action::ExtractBuried { from, index, to });
                        }
                    }
                }
            }
        }
        out
    }

    fn check(&self, action: Action) -> Result<(), IllegalMove> {
        if self.is_won() {
            return Err(IllegalMove::GameOver);
        }
        match action {
            Action::Remove(z) => self.check_remove(&[z]),
            Action::Pair(a, b) => self.check_remove(&[a, b]),
            Action::RemoveGroup(group) => self.check_group(group),
            Action::Draw => self.check_draw(),
            Action::TurnLastReserve(zone) => self.check_turn_last_reserve(zone),
            Action::Redeal => self.check_redeal(),
            Action::Fill if self.spec.has_manual_fill() => self.compaction_plan().map(|_| ()),
            Action::Fill => Err(IllegalMove::NoRule),
            Action::DealRow => self.deal_row_plan().map(|_| ()),
            Action::Move { from, count, to } => self.check_move(from, count, to),
            Action::ExtractBuried { from, index, to } => self.check_extract_buried(from, index, to),
            Action::CompoundMove { from, count, to } => {
                self.compound_move(from, count, to).map(|_| ())
            }
        }
    }

    fn apply(&mut self, action: Action) -> Result<Events, IllegalMove> {
        if let Action::CompoundMove { from, count, to } = action {
            if self.is_won() {
                return Err(IllegalMove::GameOver);
            }
            let (after, events) = self.compound_move(from, count, to)?;
            self.history.push(std::mem::replace(&mut self.state, after));
            return Ok(events);
        }
        self.check(action)?;
        let before = self.state.clone();
        let mut events = Events::new();
        match action {
            Action::Redeal => {
                if let Some(batch) = self.spec.ordered_fans() {
                    self.redeal_ordered_fans(usize::from(batch));
                } else if let Some((batch, _)) = self.spec.shuffled_fans() {
                    self.redeal_fans(usize::from(batch));
                } else {
                    self.redeal_gap_rows();
                }
                events.push(Event::StockRecycled);
            }
            Action::Fill => {
                let (stock, slots) = self.compaction_plan().expect("checked");
                self.fill(stock, slots, &mut events);
            }
            Action::TurnLastReserve(zone) => {
                self.state.zones[zone.index()][0].face_up = true;
                events.push(Event::CardFlipped {
                    zone,
                    index: 0,
                    face_up: true,
                });
            }
            Action::Draw => {
                let policy = self.spec.stock.expect("checked");
                let stock = self.spec.first_of(ZoneRole::Stock).expect("checked");
                let waste = self.spec.first_of(ZoneRole::Waste).expect("checked");
                let zones = &mut self.state.zones;
                if zones[stock.index()].is_empty() {
                    let cards: Vec<_> = zones[waste.index()].drain(..).rev().collect();
                    zones[stock.index()].extend(cards.into_iter().map(|c| CardState {
                        face_up: false,
                        ..c
                    }));
                    self.state.redeals_used = self.state.redeals_used.saturating_add(1);
                    events.push(Event::StockRecycled);
                } else {
                    let n = zones[stock.index()].len().min(policy.draw as usize);
                    for _ in 0..n {
                        let mut c = zones[stock.index()].pop().expect("bounded by stock size");
                        c.face_up = true;
                        zones[waste.index()].push(c);
                    }
                    events.push(Event::CardsMoved {
                        from: stock,
                        to: waste,
                        count: n as u8,
                    });
                }
            }
            Action::Move { from, count, to } if self.spec.clock.is_some() => {
                let mut card = self.state.zones[from.index()].pop().expect("checked");
                card.face_up = true;
                self.state.zones[to.index()].insert(0, card);
                self.state.active = Some(to);
                events.push(Event::CardsMoved { from, to, count });
            }
            Action::Move { from, count, to } => self.shift_cards(from, count, to, &mut events),
            Action::ExtractBuried { from, index, to } => {
                let card = self.state.zones[from.index()].remove(usize::from(index));
                self.state.zones[to.index()].push(card);
                self.state.buried_draw_used = true;
                events.push(Event::CardsMoved { from, to, count: 1 });
            }
            Action::CompoundMove { .. } => unreachable!("compound moves handled above"),
            Action::Remove(_) | Action::Pair(..) | Action::RemoveGroup(_) => {
                let rule = self.spec.pair.as_ref().expect("checked");
                let to = self.spec.first_of(rule.to).expect("validated");
                let zones: Vec<ZoneId> = match action {
                    Action::Remove(z) => vec![z],
                    Action::Pair(a, b) => vec![a, b],
                    Action::RemoveGroup(group) => group.as_slice().to_vec(),
                    _ => unreachable!(),
                };
                for &from in &zones {
                    let c = self.state.zones[from.index()].pop().expect("checked");
                    self.state.zones[to.index()].push(c);
                    events.push(Event::CardsMoved { from, to, count: 1 });
                }
                for from in zones {
                    self.flip_top(from, &mut events);
                }
                self.flip_uncovered(&mut events);
                if self.spec.compaction.is_some_and(|rule| {
                    rule.trigger == super::spec::CompactionTrigger::AfterRemoval
                }) {
                    if let Ok((stock, slots)) = self.compaction_plan() {
                        self.fill(stock, slots, &mut events);
                    }
                }
            }
            Action::DealRow => {
                let (stock, targets) = self.deal_row_plan().expect("checked");
                for to in targets {
                    let mut c = self.state.zones[stock.index()].pop().expect("checked");
                    c.face_up = true;
                    self.state.zones[to.index()].push(c);
                    events.push(Event::CardsMoved {
                        from: stock,
                        to,
                        count: 1,
                    });
                }
            }
        }
        self.settle(&mut events);
        self.refill(&mut events);
        self.track_waste_batches(&before);

        self.history.push(before);
        if self.is_won() {
            events.push(Event::Won);
        }
        Ok(events)
    }

    fn undo(&mut self) -> bool {
        self.history.undo(&mut self.state)
    }
    fn can_redo(&self) -> bool {
        !self.history.future.is_empty()
    }
    fn redo(&mut self) -> bool {
        self.history.redo(&mut self.state)
    }

    fn move_count(&self) -> usize {
        self.history.past.len()
    }

    fn outcome(&self) -> Outcome {
        if self.is_won() {
            Outcome::Won
        } else if self.legal_actions().is_empty() {
            Outcome::Stuck
        } else {
            Outcome::Playing
        }
    }
}

/// Deal open columns as in Nestor; all repair choices follow zone/card order.
/// The input deck is reversed (its top is at the end).
fn rank_distinct_eight_by_six(
    spec: &GameSpec,
    role: ZoneRole,
    deck: &mut Vec<CardState>,
    zones: &mut [Vec<CardState>],
) -> Result<(), SpecError> {
    let ids = spec.zones_of(role);
    let fail = || SpecError(format!("{}: invalid rank-distinct deal state", spec.id));
    if deck.len() != 52 || ids.len() != 8 || ids.iter().any(|id| !zones[id.index()].is_empty()) {
        return Err(fail());
    }
    let mut queue: VecDeque<_> = deck.drain(..).rev().collect();
    for (column, &id) in ids.iter().enumerate() {
        let mut ranks = [false; 13];
        for _ in 0..6 {
            let present = |card: CardState| ranks[usize::from(card.card.rank.value() - 1)];
            let mut selected = None;
            for _ in 0..queue.len() {
                let card = queue.pop_front().ok_or_else(fail)?;
                if !present(card) {
                    selected = Some(card);
                    break;
                }
                queue.push_back(card);
            }
            let mut card = if let Some(card) = selected {
                card
            } else {
                // With j <= 5 assigned ranks, at most 3j queued cards can all
                // repeat a rank, so at least six columns must already be full.
                // The front rank is in this column and in the queue, leaving
                // at most two prior columns containing it. Any other full
                // column has six distinct ranks, so at least one of its cards
                // has a rank absent here. Exchange just those two cards.
                let mut front = queue.pop_front().ok_or_else(fail)?;
                let prior = ids[..column]
                    .iter()
                    .find(|id| {
                        zones[id.index()]
                            .iter()
                            .all(|c| c.card.rank != front.card.rank)
                    })
                    .ok_or_else(fail)?;
                let replacement = zones[prior.index()]
                    .iter_mut()
                    .find(|card| !present(**card))
                    .ok_or_else(fail)?;
                front.face_up = true;
                std::mem::replace(replacement, front)
            };
            ranks[usize::from(card.card.rank.value() - 1)] = true;
            card.face_up = true;
            zones[id.index()].push(card);
        }
    }
    deck.extend(queue.into_iter().rev());
    Ok(())
}

/// Shuffle revision 1: suit-major deck(s), Fisher-Yates from the end with SplitMix64.
fn shuffle(deck: &mut [CardState], seed: u64) {
    let mut rng = DealRng(seed);
    for i in (1..deck.len()).rev() {
        let j = rng.below((i + 1) as u64);
        deck.swap(i, j);
    }
}

fn extract_opening_card(
    spec: &GameSpec,
    deck: &mut Vec<CardState>,
    card: Card,
    face_up: bool,
) -> Result<CardState, SpecError> {
    let index = deck
        .iter()
        .rposition(|state| state.card == card)
        .ok_or_else(|| {
            SpecError(format!(
                "{}: requested opening card is no longer in the deck",
                spec.id
            ))
        })?;
    let mut state = deck.remove(index);
    state.face_up = face_up;
    Ok(state)
}

fn deal_open_tails(
    spec: &GameSpec,
    role: ZoneRole,
    columns: &[(u8, u8)],
    deck: &mut Vec<CardState>,
    zones: &mut [Vec<CardState>],
) -> Result<(), SpecError> {
    let ids = spec.zones_of(role);
    if columns.len() != ids.len()
        || columns.iter().map(|&(h, _)| usize::from(h)).sum::<usize>() > deck.len()
    {
        return Err(SpecError(format!(
            "{}: deal heights do not fit remaining deck or target zones",
            spec.id
        )));
    }
    for row in 0..columns.iter().map(|&(h, _)| h).max().unwrap_or(0) {
        for (id, &(height, open)) in ids.iter().zip(columns) {
            if row < height {
                zones[id.index()].push(CardState {
                    face_up: height - row <= open,
                    ..deck.pop().expect("deck covers the deal")
                });
            }
        }
    }
    Ok(())
}

fn deal(spec: &GameSpec, seed: u64) -> Result<Vec<Vec<CardState>>, SpecError> {
    let run_suits: Vec<Suit> = spec
        .run_suits
        .clone()
        .unwrap_or_else(|| (0..spec.decks).flat_map(|_| Suit::ALL).collect());
    let mut deck: Vec<_> = run_suits
        .into_iter()
        .flat_map(|suit| Rank::ALL.map(|rank| Card { suit, rank }))
        .enumerate()
        .map(|(index, card)| CardState {
            instance: CardInstanceId(index),
            card,
            face_up: false,
        })
        .collect();
    shuffle(&mut deck, seed);
    let mut zones: Vec<Vec<CardState>> = vec![Vec::new(); spec.zones.len()];
    for step in &spec.deal {
        match step {
            DealStep::Staircase(role) | DealStep::OpenStaircase(role) => {
                let open = matches!(step, DealStep::OpenStaircase(_));
                let ids = spec.zones_of(*role);
                let n = ids.len();
                if n.checked_mul(n + 1)
                    .is_none_or(|twice| twice / 2 > deck.len())
                {
                    return Err(SpecError(format!(
                        "{}: not enough cards for staircase deal",
                        spec.id
                    )));
                }
                for row in 0..ids.len() {
                    for (col, id) in ids.iter().enumerate().skip(row) {
                        zones[id.index()].push(CardState {
                            face_up: open || row == col,
                            ..deck.pop().expect("deck covers the staircase")
                        });
                    }
                }
            }
            DealStep::OneEach { role, face_up } => {
                for id in spec.zones_of(*role) {
                    zones[id.index()].push(CardState {
                        face_up: *face_up,
                        ..deck.pop().expect("deck covers the deal")
                    });
                }
            }
            DealStep::BatchEach {
                role,
                count,
                face_up,
            } => {
                let ids = spec.zones_of(*role);
                if ids.len() * usize::from(*count) > deck.len() {
                    return Err(SpecError(format!(
                        "{}: not enough cards for deal batch",
                        spec.id
                    )));
                }
                for id in ids {
                    for _ in 0..*count {
                        zones[id.index()].push(CardState {
                            face_up: *face_up,
                            ..deck.pop().expect("deck covers the deal batch")
                        });
                    }
                }
            }
            DealStep::ShuffledFans { batch, .. } | DealStep::OrderedFans { batch } => {
                let fans = spec.zones_of(ZoneRole::Tableau);
                if deck.len() > fans.len() * usize::from(*batch)
                    || fans.iter().any(|fan| !zones[fan.index()].is_empty())
                {
                    return Err(SpecError(format!("{}: fans cannot fit the deal", spec.id)));
                }
                for id in fans {
                    for _ in 0..*batch {
                        let Some(mut card) = deck.pop() else {
                            break;
                        };
                        card.face_up = true;
                        zones[id.index()].push(card);
                    }
                }
            }
            DealStep::RankDistinctEightBySix { role } => {
                rank_distinct_eight_by_six(spec, *role, &mut deck, &mut zones)?;
            }
            DealStep::Heights {
                role,
                heights,
                face_up_tail,
            } => {
                let columns: Vec<_> = heights.iter().map(|&h| (h, *face_up_tail)).collect();
                deal_open_tails(spec, *role, &columns, &mut deck, &mut zones)?;
            }
            DealStep::OpenTails { role, columns } => {
                deal_open_tails(spec, *role, columns, &mut deck, &mut zones)?;
            }
            DealStep::RoundRobin { role, face_up } => {
                let ids = spec.zones_of(*role);
                for (i, card) in deck.drain(..).rev().enumerate() {
                    zones[ids[i % ids.len()].index()].push(CardState {
                        face_up: *face_up,
                        ..card
                    });
                }
            }
            DealStep::RoundRobinWithFoundationPromotions { role } => {
                let ids = spec.zones_of(*role);
                let homes = spec.zones_of(ZoneRole::Foundation);
                for (i, card) in deck.drain(..).rev().enumerate() {
                    let home = homes.iter().copied().find(|&id| {
                        spec.zones[id.index()].fixed_suit == Some(card.card.suit)
                            && zones[id.index()].last().is_some_and(|top| {
                                top.card.rank.value() + 1 == card.card.rank.value()
                            })
                    });
                    // Every card uses its scheduled column seat, even when it goes home instead.
                    let to = home.unwrap_or(ids[i % ids.len()]);
                    zones[to.index()].push(CardState {
                        face_up: true,
                        ..card
                    });
                }
            }
            DealStep::SpecificCard {
                role,
                card,
                face_up,
            } => {
                let id = spec.first_of(*role).expect("validated");
                let state = extract_opening_card(spec, &mut deck, *card, *face_up)?;
                zones[id.index()].push(state);
            }
            DealStep::RanksToPiles { role, ranks } => {
                for (id, rank) in spec.zones_of(*role).into_iter().zip(ranks) {
                    let index = deck
                        .iter()
                        .rposition(|state| state.card.rank == *rank)
                        .ok_or_else(|| {
                            SpecError(format!(
                                "{}: requested opening rank is no longer in the deck",
                                spec.id
                            ))
                        })?;
                    let mut state = deck.remove(index);
                    state.face_up = true;
                    zones[id.index()].push(state);
                }
            }
            DealStep::RankToSuitPiles { role, rank } => {
                for zone in spec.zones_of(*role) {
                    let suit = spec.zones[zone.index()].fixed_suit.expect("validated");
                    let state =
                        extract_opening_card(spec, &mut deck, Card { suit, rank: *rank }, true)?;
                    zones[zone.index()].push(state);
                }
            }
            DealStep::LastCardToSuitPile { role } | DealStep::FirstCardToSuitPile { role } => {
                if matches!(step, DealStep::LastCardToSuitPile { .. }) && deck.len() != 1 {
                    return Err(SpecError(format!(
                        "{}: last-card opening needs exactly one undealt card",
                        spec.id
                    )));
                }
                let mut card = deck.pop().ok_or_else(|| {
                    SpecError(format!(
                        "{}: single-card opening needs an undealt card",
                        spec.id
                    ))
                })?;
                let target = spec
                    .zones_of(*role)
                    .into_iter()
                    .find(|id| spec.zones[id.index()].fixed_suit == Some(card.card.suit))
                    .expect("validated suit targets");
                card.face_up = true;
                zones[target.index()].push(card);
            }
            DealStep::RankToUnsuitedPiles { role, rank } => {
                for (zone, suit) in spec.zones_of(*role).into_iter().zip(Suit::ALL) {
                    let state =
                        extract_opening_card(spec, &mut deck, Card { suit, rank: *rank }, true)?;
                    zones[zone.index()].push(state);
                }
            }
            DealStep::OpenBySuit { role } => {
                let targets = spec.zones_of(*role);
                if deck.len() != 52 || targets.iter().any(|id| !zones[id.index()].is_empty()) {
                    return Err(SpecError(format!(
                        "{}: open suit partition needs a full undealt deck and empty zones",
                        spec.id
                    )));
                }
                while let Some(mut card) = deck.pop() {
                    let suit = Suit::ALL
                        .iter()
                        .position(|&suit| suit == card.card.suit)
                        .expect("standard suit");
                    card.face_up = true;
                    zones[targets[suit].index()].push(card);
                }
            }
            DealStep::RankToColourPiles { role, rank } => {
                for (id, red) in spec.zones_of(*role).into_iter().zip([true, false]) {
                    let at = deck
                        .iter()
                        .rposition(|c| c.card.rank == *rank && c.card.suit.is_red() == red)
                        .ok_or_else(|| {
                            SpecError(format!(
                                "{}: missing opening card of required colour",
                                spec.id
                            ))
                        })?;
                    let mut card = deck.remove(at);
                    card.face_up = true;
                    zones[id.index()].push(card);
                }
            }
            DealStep::StableRankFirst { role, rank } => {
                for id in spec.zones_of(*role) {
                    zones[id.index()].sort_by_key(|card| card.card.rank != *rank);
                }
            }
            DealStep::Rest { role, face_up } => {
                let id = spec.first_of(*role).expect("validated");
                zones[id.index()].extend(deck.drain(..).map(|card| CardState {
                    face_up: *face_up,
                    ..card
                }));
            }
        }
    }
    Ok(zones)
}

#[cfg(test)]
mod tests;
