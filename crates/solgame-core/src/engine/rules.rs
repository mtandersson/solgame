//! The generic engine: interprets a [`GameSpec`] over zones of cards.

mod compound;
mod course;
mod fits;
mod gallery;
mod hands;
mod jokers;
mod knowledge;
mod opening;
mod redeal;
mod removal;
mod stock;

use std::sync::Arc;

pub use fits::Fit;
pub use hands::Hand;
pub(super) use knowledge::Seen;
use opening::{deal, needed};

#[cfg(test)]
use super::model::CardInstanceId;
use super::model::{Action, CardState, Event, Events, Game, IllegalMove, Outcome, View, ZoneView};
#[cfg(test)]
use super::spec::SuitRule;
use super::spec::{
    ClockRule, ClosedUntil, CollectRule, CompactionOrder, Course, DealId, DealRowWidth,
    EmptyAccepts, GameSpec, GapFit, HomeOrder, Link, MaxRun, MoveRule, PairMatch, PairRule,
    RankStep, Redeals, SpecError, Vacancy, WinRule, ZoneId, ZoneRole, ZoneSpec,
};
use crate::{Card, Rank, Suit};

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
    /// How often the player has drawn, where that is limited.
    draws_used: u8,
    /// Whether cards may be removed now, where that waits for a full table.
    clearing: bool,
    /// The rank called for the card turned last, from 1 to 13, where ranks are called.
    called: u8,
    /// Whether the last call has had its card.
    answered: bool,
    /// Rounds of the stock begun since a card last matched its call.
    vain_rounds: u8,
    /// Drawn cards on the columns, where they are counted by twenties. `None` before the first.
    placed: Option<u8>,
    /// Whether the cell that vanishes has done so.
    cell_gone: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleGame {
    spec: Arc<GameSpec>,
    seed: u64,
    initial_foundation_base: Option<Rank>,
    /// Cards (or piles) the deal starts with where the player must clear them.
    opening_goal: usize,
    /// The card that must lie on top of the last pile.
    last_card: Option<Card>,
    state: Snapshot,
    /// Full snapshots make undo atomic, including flips and recycling.
    history: crate::History<Snapshot>,
}

/// Whether these ranks are different and all in one run of this length, in which the
/// Ace follows the King.
fn fit_one_run(ranks: &[Rank], len: u8) -> bool {
    let distinct = (1..ranks.len()).all(|i| !ranks[..i].contains(&ranks[i]));
    distinct
        && ranks.iter().any(|first| {
            let after = |rank: &Rank| (rank.value() + 13 - first.value()) % 13;
            ranks.iter().all(|rank| after(rank) < len)
        })
}

/// Whether a foundation can begin with this card, as far as its colour goes.
fn starts_in_colour(home: &ZoneSpec, first: Card) -> bool {
    home.first_colour.is_none_or(|colour| colour.holds(first))
}

impl RuleGame {
    /// Drop the undo history, for a search that never goes back.
    pub(super) fn forget_history(&mut self) {
        self.history = crate::History::new();
    }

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
        if let Some(grid) = spec.gap_grid() {
            // The cards leave after the deal, so their positions form the first gaps.
            let of_rank = |zones: &[Vec<CardState>], index: usize, rank| {
                zones[index].first().is_some_and(|c| c.card.rank == rank)
            };
            if let Some(rank) = grid.aside {
                let aside = needed(&spec, ZoneRole::Discard)?;
                for index in 0..grid.slots() {
                    if of_rank(&zones, index, rank) {
                        let card = zones[index].pop();
                        zones[aside.index()].extend(card);
                    }
                }
            }
            if grid.firsts_left {
                let first = grid.ranks.0;
                let columns = usize::from(grid.columns);
                for left in (0..grid.slots()).step_by(columns) {
                    let loose =
                        (0..grid.slots()).find(|&i| i % columns > 0 && of_rank(&zones, i, first));
                    if let Some(from) = loose.filter(|_| !of_rank(&zones, left, first)) {
                        zones.swap(from, left);
                    }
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
        let mut game = Self {
            spec,
            seed,
            initial_foundation_base,
            opening_goal: 0,
            last_card: None,
            state: Snapshot {
                zones,
                redeals_used: 0,
                buried_draw_used: false,
                active,
                waste_batches: Vec::new(),
                draws_used: 0,
                clearing: false,
                called: 0,
                answered: false,
                vain_rounds: 1,
                placed: None,
                cell_gone: false,
            },
            history: crate::History::new(),
        };
        // The deal itself can hold a first set.
        game.take_totals(&mut Events::new());
        game.opening_goal = game.left_to_clear();
        if game.spec.names_last_card {
            let rows = game.spec.zones_of(ZoneRole::Tableau);
            // The first two can only be covered or leave the front to another card.
            let named = 2 + (seed % (rows.len() as u64 - 2)) as usize;
            game.last_card = game.zone(rows[named]).last().map(|state| state.card);
        }
        Ok(game)
    }

    pub fn spec(&self) -> &GameSpec {
        &self.spec
    }
    /// The card that must lie on top of the last pile, if the deal names one.
    pub fn last_card(&self) -> Option<Card> {
        self.last_card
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
    /// The same board with every card face up, for showing hidden cards. It is
    /// only for looking at: never play on it or ask it for a hint.
    pub fn with_open_cards(&self) -> Self {
        let mut open = self.clone();
        for card in open.state.zones.iter_mut().flatten() {
            card.face_up = true;
        }
        open
    }
    pub fn has_hidden_cards(&self) -> bool {
        self.state.zones.iter().flatten().any(|card| !card.face_up)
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

    /// Whether a zone that covers this one still holds cards, or its turn has not come.
    pub fn is_covered(&self, zone: ZoneId) -> bool {
        if let Some(home) = self.spec.zones[zone.index()].leaves_after {
            return self.cards_in(ZoneRole::Foundation) < usize::from(home);
        }
        let spec = &self.spec.zones[zone.index()];
        if spec.stays_open && spec.capacity != Some(self.zone(zone).len() as u8) {
            return false;
        }
        let covers = &spec.blocked_by;
        let holds = |cover: &ZoneId| !self.zone(*cover).is_empty();
        if spec.freed_by_any {
            covers.iter().all(holds)
        } else {
            covers.iter().any(holds)
        }
    }

    /// Whether the whole pile `from` is all that lies on `to`, and may go down there.
    fn drops_onto(&self, from: ZoneId, count: usize, to: ZoneId) -> bool {
        let covers = &self.spec.zones[to.index()].blocked_by;
        self.spec.drops_down
            && count == self.zone(from).len()
            && covers.contains(&from)
            && covers.iter().all(|&c| c == from || self.zone(c).is_empty())
            && self.zone(to).last().is_some_and(|top| top.face_up)
    }

    /// A zone's top card can be played unless covering zones still hold cards.
    fn playable_top(&self, id: ZoneId) -> Option<Card> {
        if id.index() >= self.spec.zones.len() || self.is_covered(id) {
            return None;
        }
        self.zone(id).last().map(|c| c.card)
    }

    /// Whether the top `count` cards of `from` could be picked up: playable,
    /// face up, forming a run under some rule that leaves the zone.
    pub fn can_lift(&self, from: ZoneId, count: usize) -> bool {
        let Some(role) = self.role(from) else {
            return false;
        };
        let pile = self.zone(from);
        if count == 0
            || count > pile.len()
            || self.playable_top(from).is_none()
            || self.is_settled(from)
        {
            return false;
        }
        if self.is_head(from, count) {
            return false;
        }
        if role == ZoneRole::Reserve {
            if let Some(home) = self.spec.indicator_home(from) {
                return count == 1 && self.check_move(from, 1, home).is_ok();
            }
        }
        if self.spec.gap_grid().is_some() || self.follows_course(Course::Exchanges) {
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
                        MaxRun::OneToEmpty => true,
                        MaxRun::WholePile | MaxRun::WholeRun => count == pile.len(),
                        MaxRun::OneOrWholeRun => count == 1 || count == pile.len(),
                        MaxRun::WholeRunOfSeveral => count > 1 && count == pile.len(),
                        MaxRun::FreeCellsOnly => {
                            count <= self.empty_cell_count() + 1
                                || self.spec.drops_down && count == pile.len()
                        }
                        MaxRun::Unlimited
                        | MaxRun::UnlimitedWithEmptyBuffers
                        | MaxRun::FreeCells => true,
                    };
                    size_ok
                        && (rule.max_run == MaxRun::WholePile
                            || self.is_run(run, self.run_link(from, rule)))
                })
    }

    /// This position without its undo history.
    pub(super) fn proof_position(&self) -> Self {
        Self {
            spec: Arc::clone(&self.spec),
            seed: self.seed,
            initial_foundation_base: self.initial_foundation_base,
            opening_goal: self.opening_goal,
            last_card: self.last_card,
            state: self.state.clone(),
            history: crate::History::new(),
        }
    }

    fn shift_cards(&mut self, from: ZoneId, count: u8, to: ZoneId, events: &mut Events) {
        let zones = &mut self.state.zones;
        let at = zones[from.index()].len() - usize::from(count);
        let run: Vec<_> = zones[from.index()].drain(at..).collect();
        zones[to.index()].extend(run);
        self.state.cell_gone |= self.spec.zones[from.index()].vanishes;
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
        // Saves from before these games moved runs through the cells hold shortcuts
        // that are plain moves now.
        if self
            .rule_for(ZoneRole::Tableau, ZoneRole::Tableau)
            .is_some_and(|rule| rule.max_run == MaxRun::FreeCells)
        {
            let mut after = self.proof_position();
            let events = after.apply(Action::Move { from, count, to })?;
            return Ok((after.state, events));
        }
        let steps = self
            .compound_steps(from, usize::from(count), to)
            .ok_or_else(|| {
                if self.buffered_chunks(from, count.into()).is_some() {
                    IllegalMove::RunTooLong
                } else {
                    IllegalMove::BrokenRun
                }
            })?;

        // Stable, bounded choreography through the cells and the columns that were
        // empty at first. Refuse rather than search other ways. Only the original
        // source may turn a card before the last step, exactly when its last selected
        // card leaves. Neither staging nor replay uses it.
        let exposed_index = (self.zone(from).len() - usize::from(count))
            .checked_sub(1)
            .filter(|&index| self.spec.flip_exposed && !self.zone(from)[index].face_up)
            .filter(|_| !self.turns_by_hand(from));
        let mut proof = self.proof_position();
        let last = steps.len() - 1;
        let mut left = count;
        for (i, (source, count, to)) in steps.into_iter().enumerate() {
            let events = proof.apply(Action::Move {
                from: source,
                count,
                to,
            })?;
            let leaves = source == from;
            if leaves {
                left -= count;
            }
            if i != last {
                let moved = Event::CardsMoved {
                    from: source,
                    to,
                    count,
                };
                let expected_flip = exposed_index.filter(|_| leaves && left == 0);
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

    /// The cards that fill the gaps, in order: from where to where.
    fn compaction_plan(&self) -> Result<Vec<(ZoneId, ZoneId)>, IllegalMove> {
        let rule = self.spec.compaction.ok_or(IllegalMove::NoRule)?;
        let stock = self.spec.first_of(ZoneRole::Stock);
        let mut left = stock.map_or(0, |stock| self.zone(stock).len());
        let slots = self.spec.zones_of(rule.to);
        let mut held: Vec<_> = slots.iter().map(|&z| !self.zone(z).is_empty()).collect();
        let mut plan = Vec::new();
        let slide = |held: &mut Vec<bool>, plan: &mut Vec<_>, step: Option<usize>| {
            for from in 0..slots.len() {
                let mut to = from;
                match step {
                    _ if !held[from] => continue,
                    None => to = held[..from].iter().position(|held| !held).unwrap_or(from),
                    Some(step) => {
                        while to >= step && !held[to - step] {
                            to -= step;
                        }
                    }
                }
                if from != to {
                    held.swap(from, to);
                    plan.push((slots[from], slots[to]));
                }
            }
        };
        let mut deal = |held: &mut Vec<bool>, plan: &mut Vec<_>| {
            for (held, &to) in held.iter_mut().zip(&slots).filter(|(held, _)| !**held) {
                if let Some(stock) = stock.filter(|_| left > 0) {
                    left -= 1;
                    *held = true;
                    plan.push((stock, to));
                }
            }
        };
        match rule.order {
            CompactionOrder::CloseUp => slide(&mut held, &mut plan, None),
            CompactionOrder::Upwards { columns } => {
                slide(&mut held, &mut plan, Some(columns.into()));
            }
            CompactionOrder::GapsFirst | CompactionOrder::GapsOnly => {}
        }
        deal(&mut held, &mut plan);
        if rule.order == CompactionOrder::GapsFirst {
            slide(&mut held, &mut plan, None);
        }
        if plan.is_empty() {
            Err(IllegalMove::NothingToFill)
        } else {
            Ok(plan)
        }
    }

    fn fill(&mut self, plan: Vec<(ZoneId, ZoneId)>, events: &mut Events) {
        for (from, to) in plan {
            if let Some(card) = self.state.zones[from.index()].last_mut() {
                card.face_up = true;
            }
            self.move_top(from, to, events);
        }
    }

    /// Put the top card of one pile on another, if there is one.
    fn move_top(&mut self, from: ZoneId, to: ZoneId, events: &mut Events) {
        if let Some(card) = self.state.zones[from.index()].pop() {
            self.state.zones[to.index()].push(card);
            events.push(Event::CardsMoved { from, to, count: 1 });
        }
    }

    /// Collect finished runs and expose the cards beneath them, to a fixpoint.
    fn settle(&mut self, events: &mut Events) {
        let Some(rule) = self.spec.collect else {
            return;
        };
        if rule.across {
            self.collect_across(rule, events);
            return;
        }
        for from in self.spec.zones_of(rule.from) {
            loop {
                let pile = &self.state.zones[from.index()];
                // The four Aces of a colour go home on their own.
                let aces = rule.link.rank == RankStep::DescendingByTwoAcesApart
                    && pile.last().is_some_and(|top| top.card.rank == Rank::Ace);
                let len = if aces { 4 } else { rule.len };
                let Some(start) = pile.len().checked_sub(len.into()) else {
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
                let Some(to) = self.home_with_room(rule, len, run[0].card) else {
                    break;
                };
                let run: Vec<_> = self.state.zones[from.index()].drain(start..).collect();
                self.state.zones[to.index()].extend(run);
                events.push(Event::CardsMoved {
                    from,
                    to,
                    count: len,
                });
                events.push(Event::RunCompleted {
                    from,
                    to,
                    count: len,
                });
                self.flip_top(from, events);
            }
        }
    }

    /// Where a finished run that begins with `first` goes.
    fn home_with_room(&self, rule: CollectRule, len: u8, first: Card) -> Option<ZoneId> {
        let homes = self.spec.zones_of(rule.to).into_iter();
        let mut homes = homes.map(|id| (id, &self.spec.zones[id.index()]));
        let kept_apart = homes.clone().any(|(_, home)| home.runs_only);
        let found = homes.find(|&(to, home)| {
            let held = self.zone(to).len();
            let room = || {
                home.capacity
                    .is_some_and(|most| held + usize::from(len) <= usize::from(most))
            };
            let starts = match home.empty_override {
                Some(EmptyAccepts::Rank(rank)) => first.rank == rank,
                Some(EmptyAccepts::AllBut(ranks)) => !ranks.contains(&first.rank),
                _ => true,
            };
            starts
                && home.runs_only == kept_apart
                && home.fixed_suit.is_none_or(|suit| suit == first.suit)
                && starts_in_colour(home, first)
                && (held == 0 || room())
        });
        found.map(|(to, _)| to)
    }

    /// Collect the cards on top of all piles once they fit each other.
    fn collect_across(&mut self, rule: CollectRule, events: &mut Events) {
        let piles = self.spec.zones_of(rule.from);
        let tops: Vec<_> = piles
            .iter()
            .filter_map(|&pile| self.zone(pile).last())
            .filter(|top| top.face_up)
            .map(|top| top.card)
            .collect();
        let whole = tops.len() == usize::from(rule.len)
            && tops.windows(2).all(|two| rule.link.holds(two[1], two[0]));
        let home = tops
            .first()
            .and_then(|&first| self.home_with_room(rule, rule.len, first));
        let Some(to) = home.filter(|_| whole) else {
            return;
        };
        for from in piles {
            self.move_top(from, to, events);
        }
    }

    /// Turn up the top card of every covered zone whose covering zones are now all empty.
    /// A card in a cell above a column turns the top card of that column down instead.
    fn flip_uncovered(&mut self, events: &mut Events) {
        if !self.spec.flip_exposed {
            return;
        }
        for (i, spec) in self.spec.zones.iter().enumerate() {
            let zone = ZoneId(i as u16);
            let Some(&cover) = spec.blocked_by.first() else {
                continue;
            };
            let face_up = !self.is_covered(zone);
            if !face_up && self.role(cover) != Some(ZoneRole::Cell) {
                continue;
            }
            let pile = &mut self.state.zones[i];
            if let Some(top) = pile.last_mut() {
                if top.face_up != face_up {
                    top.face_up = face_up;
                    events.push(Event::CardFlipped {
                        zone,
                        index: (pile.len() - 1) as u16,
                        face_up,
                    });
                }
            }
        }
    }

    /// Whether a hidden card at the end of this column waits for the player.
    fn turns_by_hand(&self, zone: ZoneId) -> bool {
        self.role(zone) == Some(ZoneRole::Tableau)
            && self.spec.zones[zone.index()].manual_last_reveal
    }

    fn flip_top(&mut self, zone: ZoneId, events: &mut Events) {
        let sleeps = self.spec.wakes_reserves && self.role(zone) == Some(ZoneRole::Reserve)
            || self.sleeps(zone);
        let by_hand = self.turns_by_hand(zone);
        if !self.spec.flip_exposed || sleeps || by_hand {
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

    /// The pile whose top card Clock turns next; `None` in every other game.
    pub fn clock_active(&self) -> Option<ZoneId> {
        self.spec.clock.and(self.state.active)
    }

    /// The zone of the last played card, where the next one must come from another side.
    pub fn last_side_played(&self) -> Option<ZoneId> {
        self.state.active.filter(|_| !self.spec.sides.is_empty())
    }

    /// Whether the last played card came from a side that `zone` is part of.
    fn shares_side_with_last(&self, zone: ZoneId) -> bool {
        self.last_side_played().is_some_and(|last| {
            let mut sides = self.spec.sides.iter();
            sides.any(|side| side.contains(&last) && side.contains(&zone))
        })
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
        if self.spec.gap_grid().is_some() {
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
            let card = self.zone(from).first().ok_or(IllegalMove::Empty)?.card;
            return if self.fits_gap(card, to) {
                Ok(())
            } else {
                Err(IllegalMove::DoesNotFit)
            };
        }
        if let Some(clock) = self.spec.clock {
            return self.check_clock(clock, from, count, to);
        }
        let from_role = self.role(from).ok_or(IllegalMove::UnknownZone)?;
        if self.follows_course(Course::Exchanges) {
            return self.check_exchange(from, count, to);
        }
        if self.follows_course(Course::Captures) && from_role == ZoneRole::Tableau {
            return match self.role(to) {
                Some(ZoneRole::Tableau) if count == 1 => self.check_capture(from, to),
                Some(ZoneRole::Tableau) => Err(IllegalMove::CountOutOfRange),
                Some(_) => Err(IllegalMove::NoRule),
                None => Err(IllegalMove::UnknownZone),
            };
        }
        if self.is_covered(from) || self.is_settled(from) || self.is_head(from, usize::from(count))
        {
            return Err(IllegalMove::NotPlayable);
        }
        if self.shares_side_with_last(from) {
            return Err(IllegalMove::NotPlayable);
        }
        let to_role = self.role(to).ok_or(IllegalMove::UnknownZone)?;
        // A covered foundation still takes cards, but nothing goes on a covered column.
        if self.waits_for_opening(from_role, to_role)
            || self.waits_for_stock(from_role, to_role)
            || self.waits_for_twenty(from_role, to_role)
            || self.waits_for_step(from_role, to_role)
            || (to_role == ZoneRole::Tableau
                && !self.follows_course(Course::BuildsOnCovered)
                && self.is_covered(to)
                && !self.drops_onto(from, count.into(), to))
        {
            return Err(IllegalMove::NotPlayable);
        }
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
            MaxRun::OneToEmpty if self.zone(to).is_empty() => 1,
            MaxRun::OneToEmpty => usize::MAX,
            // Cards that need not be in sequence are not carried one by one.
            MaxRun::FreeCells if self.run_link(from, rule).rank == RankStep::Any => usize::MAX,
            MaxRun::FreeCells => self.free_cell_capacity(to),
            MaxRun::FreeCellsOnly if self.drops_onto(from, count, to) => usize::MAX,
            MaxRun::FreeCellsOnly => self.empty_cell_count() + 1,
            MaxRun::WholePile | MaxRun::WholeRun if count != pile.len() => {
                return Err(IllegalMove::CountOutOfRange)
            }
            MaxRun::OneOrWholeRun if count > 1 && count != pile.len() => {
                return Err(IllegalMove::CountOutOfRange)
            }
            MaxRun::WholeRunOfSeveral if count == 1 || count != pile.len() => {
                return Err(IllegalMove::CountOutOfRange)
            }
            MaxRun::WholePile
            | MaxRun::WholeRun
            | MaxRun::OneOrWholeRun
            | MaxRun::WholeRunOfSeveral => usize::MAX,
        };
        if count > cap {
            return Err(IllegalMove::RunTooLong);
        }
        let whole = rule.max_run == MaxRun::WholePile;
        let link = self.run_link(from, rule);
        if !whole && !self.is_run(run, link) {
            return Err(IllegalMove::BrokenRun);
        }
        // Between columns that build in ways of their own, a run must suit both.
        let own = |zone: ZoneId| self.spec.zones[zone.index()].run_override;
        if own(from).is_some() && own(to).is_some_and(|link| !self.is_run(run, link)) {
            return Err(IllegalMove::BrokenRun);
        }
        // A whole pile is matched by the card on top of it, not the one underneath.
        let base = if whole {
            run[run.len() - 1].card
        } else {
            run[0].card
        };
        match self.check_landing(from, base, count, to, rule) {
            Err(_) if count == pile.len() && self.trades(from, to) => return Ok(()),
            result => result?,
        }
        // A joker in front of a run must fit below and above it as one card.
        if base.is_joker() && count > 1 && !self.zone(to).is_empty() {
            let onto = self.spec.zones[to.index()].onto_override;
            let onto = onto.unwrap_or(rule.onto);
            if !jokers::lands(self.zone(to), run, onto, link) {
                return Err(IllegalMove::DoesNotFit);
            }
        }
        Ok(())
    }

    /// What may lie on each other in cards that leave `from` together.
    fn run_link(&self, from: ZoneId, rule: &MoveRule) -> Link {
        self.spec.zones[from.index()]
            .run_override
            .unwrap_or(rule.run)
    }

    /// Whether each of these cards may lie on the one before it.
    fn is_run(&self, run: &[CardState], link: Link) -> bool {
        let apart = matches!(
            self.spec.course,
            Some(Course::JokersBlock | Course::JokersMatchAll)
        );
        if self.spec.jokers > 0 && !apart && link.rank != RankStep::Any {
            return jokers::linked(run, link);
        }
        let equal = |p: &[CardState]| p[1].card.rank == p[0].card.rank;
        run.windows(2).all(|p| link.holds(p[1].card, p[0].card))
            && (link.rank != RankStep::SuitedOrEqual
                || run.windows(2).all(equal)
                || !run.windows(2).any(equal))
    }

    /// The immutable rank selected by the opening deal, when this rule is used.
    pub fn initial_foundation_base(&self) -> Option<Rank> {
        self.initial_foundation_base
    }

    /// The rank that completes a home built in equal steps through all ranks.
    fn last_rank_of(&self, home: ZoneId) -> Option<Rank> {
        let first = self.zone(home).first()?.card.rank;
        let link = self.spec.zones[home.index()].onto_override?;
        let RankStep::Advance(step) = link.rank else {
            return None;
        };
        let place = usize::from(first.value() - 1 + 13 - step.value()) % Rank::ALL.len();
        Some(Rank::ALL[place])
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

    /// Whether `zone` takes cards already, or still waits for the stock to run out or
    /// for its column to begin.
    pub fn is_open(&self, zone: ZoneId) -> bool {
        let Some(spec) = self.spec.zones.get(zone.index()) else {
            return true;
        };
        if spec.vanishes && self.state.cell_gone {
            return false;
        }
        let under = spec.starts_over.map(|over| over.column);
        let opened = |by: ZoneId| match self.spec.zones[by.index()].role {
            ZoneRole::Foundation => self.is_full(by),
            _ => self.zone(by).is_empty(),
        };
        spec.opens_after.is_none_or(opened)
            && under.is_none_or(|column| !self.zone(column).is_empty())
    }

    fn is_full(&self, zone: ZoneId) -> bool {
        let most = self.spec.zones[zone.index()].capacity;
        most.is_some_and(|most| self.zone(zone).len() == usize::from(most))
    }

    fn first_home_is_full(&self) -> bool {
        let first = self.spec.first_of(ZoneRole::Foundation);
        first.is_some_and(|home| self.is_full(home))
    }

    /// Whether the foundations are still closed because cards are left to turn.
    fn homes_are_closed(&self) -> bool {
        self.follows_course(Course::StockFirst)
            && self.cards_in(ZoneRole::Stock) + self.cards_in(ZoneRole::Waste) > 0
    }

    /// What a move may put on `zone` when it holds no card. `None` when no move can
    /// land there: piles filled only by a deal, a refill or a completed run.
    pub fn vacancy(&self, zone: ZoneId) -> Option<Vacancy> {
        let home = self.spec.zones.get(zone.index()).filter(|home| {
            !home.runs_only
                && (home.role != ZoneRole::Foundation || !self.homes_are_closed())
                && self.is_open(zone)
                && (home.role != ZoneRole::Tableau || !self.is_covered(zone))
        })?;
        let mut left_suit = self.suit_to_start(zone);
        // The first rank may be settled, or still missing, by the other homes.
        let settled = match self
            .spec
            .home_order
            .filter(|_| home.role == ZoneRole::Foundation)
        {
            Some(HomeOrder::AsBefore) => {
                let homes = self.spec.zones_of(ZoneRole::Foundation);
                let at = homes.iter().position(|&home| home == zone)?;
                if at > 0 && self.zone(homes[at - 1]).is_empty() {
                    return None;
                }
                None
            }
            Some(HomeOrder::LeftToRight) => {
                let homes = self.spec.zones_of(ZoneRole::Foundation);
                let at = homes.iter().position(|&home| home == zone)?;
                if at > 0 && self.zone(homes[at - 1]).is_empty() {
                    return None;
                }
                None
            }
            Some(HomeOrder::AllAlike) => self.shared_foundation_base(),
            Some(HomeOrder::ColumnByColumn) => {
                let homes = self.spec.zones_of(ZoneRole::Foundation);
                let at = homes.iter().position(|&home| home == zone)?;
                if at > 0 && self.zone(homes[at - 1]).is_empty() {
                    return None;
                }
                left_suit = at.checked_sub(4).and_then(|left| {
                    let first = self.zone(homes[left]).first();
                    first.map(|first| first.card.suit)
                });
                None
            }
            Some(HomeOrder::OneWay | HomeOrder::SuitsAlike) | None => None,
        };
        let any = Vacancy {
            rank: settled,
            or: None,
            suit: home.fixed_suit.or(left_suit),
            colour: home.first_colour,
            not: &[],
        };
        let only = |rank| Vacancy {
            rank: Some(rank),
            ..any
        };
        if self.follows_course(Course::Calls) && home.role == ZoneRole::Foundation {
            return self.called_rank().map(only);
        }
        let mut found = None;
        for rule in self.spec.rules.iter().filter(|rule| rule.to == home.role) {
            if self.spec.zones_of(rule.from).iter().all(|&id| id == zone) {
                continue;
            }
            let accepts = if home.foundation_indicator.is_some() {
                self.indicator_start_rank(zone).map(only)
            } else if home.rank_groups.is_some() {
                Some(only(Rank::Ace))
            } else {
                match home.empty_override.unwrap_or(rule.empty) {
                    EmptyAccepts::Rank(rank) => Some(only(rank)),
                    EmptyAccepts::Card(card) => Some(Vacancy {
                        suit: Some(card.suit),
                        ..only(card.rank)
                    }),
                    EmptyAccepts::EitherRank(rank, other) => Some(Vacancy {
                        or: Some(other),
                        ..only(rank)
                    }),
                    EmptyAccepts::FoundationBase => self.foundation_base().map(only),
                    EmptyAccepts::SharedFoundationBase => {
                        Some(self.shared_foundation_base().map_or(any, only))
                    }
                    EmptyAccepts::InitialFoundationBase => self.initial_foundation_base().map(only),
                    EmptyAccepts::AfterInitialBase => self.after_initial_base().map(only),
                    EmptyAccepts::BelowFoundationBase => self.below_foundation_base().map(only),
                    EmptyAccepts::RankInNewColour(rank) | EmptyAccepts::RankInNewSuit(rank) => {
                        Some(only(rank))
                    }
                    EmptyAccepts::LastRankOf(home) => self.last_rank_of(home).map(only),
                    EmptyAccepts::RankFirst(rank) => Some(if self.all_first(rank, home.role) {
                        any
                    } else {
                        only(rank)
                    }),
                    EmptyAccepts::AllBut(not) => Some(Vacancy { not, ..any }),
                    EmptyAccepts::RunWithMates(_) => Some(any),
                    EmptyAccepts::AnyAfter(role) => (self.cards_in(role) == 0).then_some(any),
                    EmptyAccepts::BaseUntilFull if self.first_home_is_full() => Some(any),
                    EmptyAccepts::BaseUntilFull => self.foundation_base().map(only),
                    EmptyAccepts::RankUntil(_, role) if self.cards_in(role) == 0 => Some(any),
                    EmptyAccepts::RankUntil(rank, _) => Some(only(rank)),
                    EmptyAccepts::Any => Some(any),
                    EmptyAccepts::None => None,
                }
            };
            // Routes that disagree on the rank leave only the suit certain.
            found = match (found, accepts) {
                (Some(old), Some(new)) if old != new => Some(any),
                (old, new) => old.or(new),
            };
        }
        found
    }

    /// As [`Self::vacancy`], and also what a pair would bring to an empty foundation:
    /// a King with his Queen, or a Jack with everything below him.
    pub fn awaited(&self, zone: ZoneId) -> Option<Vacancy> {
        let home = self.spec.zones.get(zone.index())?;
        let pair = self.spec.pair.as_ref();
        if pair.is_some_and(|rule| rule.matching == PairMatch::CourtInSuit && rule.to == home.role)
        {
            let royal = home.capacity == Some(2);
            return Some(Vacancy {
                rank: Some(if royal { Rank::King } else { Rank::Jack }),
                or: None,
                suit: home.fixed_suit,
                colour: home.first_colour,
                not: &[],
            });
        }
        self.vacancy(zone)
    }

    /// The rank the first card sent home set for every foundation.
    fn shared_foundation_base(&self) -> Option<Rank> {
        self.spec
            .zones_of(ZoneRole::Foundation)
            .iter()
            .find_map(|&home| self.zone(home).first())
            .map(|first| first.card.rank)
    }

    /// The rank that ends every foundation, once their first rank is known.
    fn below_foundation_base(&self) -> Option<Rank> {
        self.shared_foundation_base()
            .map(|base| Rank::ALL[(usize::from(base.value()) + 11) % 13])
    }

    fn after_initial_base(&self) -> Option<Rank> {
        self.initial_foundation_base()
            .map(|base| Rank::ALL[usize::from(base.value()) % 13])
    }

    /// Whether the game must be opened with another kind of move first.
    fn waits_for_opening(&self, from: ZoneRole, to: ZoneRole) -> bool {
        self.spec.opens_from.is_some_and(|role| {
            (from, to) != (role, ZoneRole::Foundation) && self.cards_in(ZoneRole::Foundation) == 0
        })
    }

    /// Whether building on the columns has to wait until the stock is empty.
    fn waits_for_stock(&self, from: ZoneRole, to: ZoneRole) -> bool {
        self.spec.builds_last
            && matches!(from, ZoneRole::Tableau | ZoneRole::Waste)
            && to == ZoneRole::Tableau
            && self.cards_in(ZoneRole::Stock) > 0
    }

    /// Whether the pile `to` takes no cards from `from`, or not yet.
    fn is_closed_to(&self, to: ZoneId, from: ZoneId) -> bool {
        let closed = self.spec.zones[to.index()].closed_to.as_ref();
        closed.is_some_and(|closed| {
            let lasts = match closed.until {
                ClosedUntil::Redeal => self.state.redeals_used == 0,
                ClosedUntil::NoStock => self.cards_in(ZoneRole::Stock) > 0,
                ClosedUntil::Never => return closed.piles.contains(&from),
            };
            lasts && closed.piles.contains(&from) && !self.zone(to).is_empty()
        })
    }

    /// Whether every card of this rank is the first of a pile of this role.
    fn all_first(&self, rank: Rank, role: ZoneRole) -> bool {
        let first = |pile: &&Vec<CardState>| pile.first().is_some_and(|c| c.card.rank == rank);
        self.piles_of(role).filter(first).count() == 4 * usize::from(self.spec.decks)
    }

    /// Whether the cards in the other foundations let `card` onto `to`.
    fn follows_other_homes(&self, card: Card, to: ZoneId) -> bool {
        let Some(order) = self.spec.home_order else {
            return true;
        };
        let homes = self.spec.zones_of(ZoneRole::Foundation);
        match order {
            HomeOrder::AsBefore => match homes.iter().position(|&home| home == to) {
                None | Some(0) => true,
                Some(at) => self
                    .zone(homes[at - 1])
                    .iter()
                    .any(|other| other.card.rank == card.rank),
            },
            HomeOrder::LeftToRight => {
                let at = homes.iter().position(|&home| home == to);
                let before = at.and_then(|at| at.checked_sub(1));
                !self.zone(to).is_empty()
                    || before.is_none_or(|before| !self.zone(homes[before]).is_empty())
            }
            HomeOrder::AllAlike => {
                let next = self.zone(to).len();
                homes
                    .iter()
                    .filter_map(|&home| self.zone(home).get(next))
                    .all(|other| other.card.rank == card.rank)
            }
            HomeOrder::OneWay => {
                let goes_up = |low: Card, high: Card| {
                    low.rank.value() % Rank::ALL.len() as u8 + 1 == high.rank.value()
                };
                let Some(top) = self.zone(to).last() else {
                    return true;
                };
                homes
                    .iter()
                    .find_map(|&home| self.zone(home).get(..2))
                    .is_none_or(|two| goes_up(two[0].card, two[1].card) == goes_up(top.card, card))
            }
            HomeOrder::ColumnByColumn => {
                !self.zone(to).is_empty() || self.starts_next_home(card, to, &homes)
            }
            HomeOrder::SuitsAlike => {
                let next = self.zone(to).len();
                let mut mates = homes.iter().filter_map(|&home| self.zone(home).get(next));
                mates.all(|other| other.card.suit == card.suit)
            }
        }
    }

    /// Where these cards go when they are removed.
    fn home_of_removed(&self, rule: &PairRule, zones: &[ZoneId]) -> Option<ZoneId> {
        let first = self.spec.first_of(rule.to)?;
        if rule.matching != PairMatch::CourtInSuit {
            return Some(first);
        }
        let card = self.zone(*zones.first()?).last()?.card;
        let royal = matches!(card.rank, Rank::King | Rank::Queen);
        let takes = |home: &ZoneId| {
            let home = &self.spec.zones[home.index()];
            home.fixed_suit == Some(card.suit) && royal == (home.capacity == Some(2))
        };
        let mut homes = self.spec.zones_of(rule.to).into_iter();
        Some(homes.find(takes).unwrap_or(first))
    }

    /// How many open cards at the end of the pile follow each other like this.
    fn open_run(&self, zone: ZoneId, link: Link) -> usize {
        let pile = self.zone(zone);
        let open = pile.iter().rev().take_while(|card| card.face_up).count();
        let linked = pile[pile.len() - open..]
            .windows(2)
            .rev()
            .take_while(|two| link.holds(two[1].card, two[0].card))
            .count();
        (linked + 1).min(open)
    }

    /// Whether the last `count` cards of `from` take a column further the way its last
    /// two cards go. The first of them is `card`.
    fn goes_on(&self, column: ZoneId, card: Card, from: ZoneId, count: usize) -> bool {
        let source = self.zone(from);
        let above = &source[source.len() + 1 - count..];
        let under = &self.zone(column)[self.zone(column).len().saturating_sub(2)..];
        let ranks = under.iter().map(|under| under.card.rank);
        let ranks: Vec<_> = ranks
            .chain([card.rank])
            .chain(above.iter().map(|above| above.card.rank))
            .collect();
        let mut ways = ranks.windows(2).map(|two| two[1] > two[0]);
        let first = ways.next();
        ways.all(|way| Some(way) == first)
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
        if (dest_spec.role == ZoneRole::Foundation || self.role(from) == Some(ZoneRole::Tableau))
            && self.homes_are_closed()
        {
            return Err(IllegalMove::NotPlayable);
        }
        if dest_spec.runs_only || (self.zone(to).is_empty() && !starts_in_colour(dest_spec, base)) {
            return Err(IllegalMove::DoesNotFit);
        }
        if self.zone(to).is_empty() && self.suit_to_start(to).is_some_and(|suit| base.suit != suit)
        {
            return Err(IllegalMove::DoesNotFit);
        }
        if !self.is_open(to) || self.is_closed_to(to, from) {
            return Err(IllegalMove::NotPlayable);
        }
        if self.follows_course(Course::DiamondsHome) && dest_spec.role == ZoneRole::Tableau {
            let pile = self.zone(from);
            let moved = &pile[pile.len().saturating_sub(count)..];
            if moved
                .iter()
                .chain(self.zone(to).last())
                .any(|c| c.card.suit == Suit::Diamonds)
            {
                return Err(IllegalMove::DoesNotFit);
            }
        }
        if let Some(marker) = dest_spec.foundation_indicator {
            let correct_source = if self.zone(to).len() == 12 {
                from == marker.source
            } else {
                matches!(rule.from, ZoneRole::Tableau | ZoneRole::Waste)
            };
            if count != 1 || !correct_source {
                return Err(IllegalMove::NotPlayable);
            }
        } else if rule.from == ZoneRole::Reserve && self.spec.indicator_home(from).is_some() {
            return Err(IllegalMove::NotPlayable);
        }
        if let Some(most) = self.spec.longest_run {
            if dest_spec.role == ZoneRole::Tableau
                && self.open_run(to, rule.onto) + count > usize::from(most)
            {
                return Err(IllegalMove::DoesNotFit);
            }
        }
        let room = dest_spec.capacity.filter(|_| !self.swaps(from, to));
        if room.is_some_and(|c| self.zone(to).len() + count > c as usize) {
            return Err(IllegalMove::DoesNotFit);
        }
        if !self.may_be_built_on(to) {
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
        if let Some(ranks) = dest_spec.ranks {
            let next = ranks.get(self.zone(to).len());
            return if count == 1 && next == Some(&base.rank) {
                Ok(())
            } else {
                Err(IllegalMove::DoesNotFit)
            };
        }
        if dest_spec.one_way && !self.goes_on(to, base, from, count) {
            return Err(IllegalMove::DoesNotFit);
        }
        if dest_spec.role == ZoneRole::Foundation && !self.follows_other_homes(base, to) {
            return Err(IllegalMove::DoesNotFit);
        }
        if self.follows_course(Course::Calls) {
            return if self.called_rank() == Some(base.rank) {
                Ok(())
            } else {
                Err(IllegalMove::DoesNotFit)
            };
        }
        let on_top = self.zone(to).last();
        let joker = base.is_joker() || on_top.is_some_and(|top| top.card.is_joker());
        let to_cards = matches!(dest_spec.role, ZoneRole::Tableau | ZoneRole::Waste);
        let fits = match on_top {
            _ if joker && to_cards && self.follows_course(Course::JokersBlock) => false,
            Some(_) if joker && to_cards && self.follows_course(Course::JokersMatchAll) => true,
            Some(_) if dest_spec.role == ZoneRole::Tableau && self.is_head(to, 1) => true,
            None if dest_spec.foundation_indicator.is_some() => {
                self.indicator_start_rank(to) == Some(base.rank)
            }
            None => match dest_spec.empty_override.unwrap_or(rule.empty) {
                EmptyAccepts::Rank(r) => {
                    base.rank == r || (base.is_joker() && dest_spec.role == ZoneRole::Tableau)
                }
                EmptyAccepts::Card(card) => base == card,
                EmptyAccepts::EitherRank(r, other) => base.rank == r || base.rank == other,
                EmptyAccepts::FoundationBase => {
                    self.foundation_base().is_some_and(|r| base.rank == r)
                }
                EmptyAccepts::SharedFoundationBase => self
                    .shared_foundation_base()
                    .is_none_or(|rank| rank == base.rank),
                EmptyAccepts::InitialFoundationBase => {
                    self.initial_foundation_base() == Some(base.rank)
                }
                EmptyAccepts::AfterInitialBase => self.after_initial_base() == Some(base.rank),
                EmptyAccepts::BelowFoundationBase => {
                    self.below_foundation_base() == Some(base.rank)
                }
                EmptyAccepts::RankInNewColour(rank) => {
                    base.rank == rank
                        && self
                            .spec
                            .zones_of(dest_spec.role)
                            .iter()
                            .filter_map(|&pile| self.zone(pile).first())
                            .all(|first| first.card.suit.is_red() != base.suit.is_red())
                }
                EmptyAccepts::RankInNewSuit(rank) => {
                    base.rank == rank
                        && self
                            .spec
                            .zones_of(dest_spec.role)
                            .iter()
                            .filter_map(|&pile| self.zone(pile).first())
                            .all(|first| first.card.suit != base.suit)
                }
                EmptyAccepts::LastRankOf(home) => self.last_rank_of(home) == Some(base.rank),
                EmptyAccepts::RankFirst(rank) => {
                    base.rank == rank || self.all_first(rank, dest_spec.role)
                }
                EmptyAccepts::AllBut(ranks) => !ranks.contains(&base.rank),
                EmptyAccepts::RunWithMates(len) => {
                    let mates = self.piles_of(dest_spec.role).filter_map(|pile| pile.last());
                    let ranks = mates.map(|mate| mate.card.rank).chain([base.rank]);
                    fit_one_run(&ranks.collect::<Vec<_>>(), len)
                }
                EmptyAccepts::AnyAfter(role) => self.cards_in(role) == 0,
                EmptyAccepts::BaseUntilFull => {
                    self.first_home_is_full() || self.foundation_base() == Some(base.rank)
                }
                EmptyAccepts::RankUntil(rank, role) => {
                    base.rank == rank || self.cards_in(role) == 0
                }
                EmptyAccepts::Any => true,
                EmptyAccepts::None => false,
            },
            Some(top) if !top.face_up => self.turns_by_hand(to),
            Some(top) => {
                let onto = dest_spec.onto_override.unwrap_or(rule.onto);
                if self.spec.jokers > 0 && dest_spec.role == ZoneRole::Tableau {
                    jokers::fits(self.zone(to), base, onto)
                } else {
                    onto.holds(base, top.card)
                }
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
            [.., card] if !card.face_up && self.turns_by_hand(zone) => Ok(()),
            [card] if !card.face_up => Ok(()),
            _ => Err(IllegalMove::NotPlayable),
        }
    }

    /// Whether a still-available draw can pick this specific buried card.
    pub fn can_extract_buried(&self, from: ZoneId, index: u16) -> bool {
        let may_leave = match self.role(from) {
            Some(ZoneRole::Tableau) => {
                self.remaining_buried_draw()
                    || self.open_pack() == Some(from)
                    || index == 0 && self.follows_course(Course::BothEnds)
            }
            Some(ZoneRole::Reserve) => self.spec.loose_reserves,
            _ => false,
        };
        may_leave
            && self.spec.zones[from.index()]
                .blocked_by
                .iter()
                .all(|&blocker| self.zone(blocker).is_empty())
            && usize::from(index) + 1 < self.zone(from).len()
            && self.zone(from)[usize::from(index)].face_up
    }

    /// The pile that lies open since the last card was dealt under it.
    pub fn open_pack(&self) -> Option<ZoneId> {
        self.state.active.filter(|_| self.spec.open_pack_row())
    }

    /// Whether the first card of this column stays there.
    fn keeps_head(&self, zone: ZoneId) -> bool {
        self.is_head(zone, self.zone(zone).len())
    }

    /// Whether the last `count` cards of a column include the first one, which stays.
    fn is_head(&self, zone: ZoneId, count: usize) -> bool {
        let pile = self.zone(zone);
        self.role(zone) == Some(ZoneRole::Tableau)
            && count == pile.len()
            && self.spec.heads.is_some()
            && self.spec.heads == pile.first().map(|first| first.card.rank)
    }

    /// The suit that the first card of this foundation must have, by its column.
    fn suit_to_start(&self, home: ZoneId) -> Option<Suit> {
        let over = self.spec.zones[home.index()].starts_over?;
        let head = self.zone(over.column).first().filter(|_| over.in_suit)?;
        Some(head.card.suit)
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
        if self.spec.raise_buried {
            return if from == to {
                Ok(())
            } else {
                Err(IllegalMove::NoRule)
            };
        }
        if from == to {
            return Err(IllegalMove::SameZone);
        }
        if !matches!(role, ZoneRole::Tableau | ZoneRole::Foundation) {
            return Err(IllegalMove::NoRule);
        }
        let rule = self
            .rule_for(self.role(from).ok_or(IllegalMove::UnknownZone)?, role)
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

    /// The zones of a role, without the rows of a table that were never dealt to.
    fn zones_in_use(&self, role: ZoneRole) -> Vec<ZoneId> {
        let mut zones = self.spec.zones_of(role);
        if let Some(DealRowWidth::GapsThenRow(length)) = self.spec.deal_row.map(|row| row.width) {
            let last = zones.iter().rposition(|&zone| !self.zone(zone).is_empty());
            let length = usize::from(length);
            zones.truncate((last.unwrap_or(0) / length + 1) * length);
        }
        zones
    }

    /// Fill the piles that name their own sources. Says whether cards left a column,
    /// which can let another empty column take them on.
    fn refill_from_own_sources(&mut self, events: &mut Events) -> bool {
        let mut left_column = false;
        for i in 0..self.spec.zones.len() {
            let holds = |&&from: &&ZoneId| !self.state.zones[from.index()].is_empty();
            let source = self.spec.zones[i].refilled_by.iter().find(holds);
            let Some(&from) = source.filter(|_| self.state.zones[i].is_empty()) else {
                continue;
            };
            let source = &mut self.state.zones[from.index()];
            let in_column = self.spec.zones[from.index()].role == ZoneRole::Tableau;
            let taken = if in_column {
                source.iter().rev().take_while(|card| card.face_up).count()
            } else {
                1
            };
            let mut cards = source.split_off(source.len() - taken);
            let was_open = cards.last().is_some_and(|card| card.face_up);
            for card in &mut cards {
                card.face_up = true;
            }
            self.state.zones[i].append(&mut cards);
            events.push(Event::CardsMoved {
                from,
                to: ZoneId(i as u16),
                count: taken as u8,
            });
            // A pile that lies face down stays that way.
            if in_column || was_open {
                self.flip_top(from, events);
            }
            left_column |= in_column;
        }
        left_column
    }

    /// Fill each empty target zone from the first nonempty source zone.
    fn refill(&mut self, events: &mut Events) {
        while self.refill_from_own_sources(events) {}
        let Some(rule) = self.spec.refill.filter(|_| !self.refills_no_more(events)) else {
            return;
        };
        if self.follows_course(Course::HandByHand) && self.cards_in(rule.to) > 0
            || self.waits_for_set()
        {
            return;
        }
        for to in self.zones_in_use(rule.to) {
            if !self.state.zones[to.index()].is_empty() {
                continue;
            }
            // The first of those that are equally full.
            let fullest = |role| {
                let sources = self.spec.zones_of(role).into_iter().rev();
                let fullest = sources.max_by_key(|&zone| self.zone(zone).len());
                fullest.filter(|&zone| !self.zone(zone).is_empty())
            };
            let Some(from) = fullest(rule.from).or_else(|| rule.fallback.and_then(fullest)) else {
                return;
            };
            for _ in 0..rule.count {
                let Some(mut card) = self.state.zones[from.index()].pop() else {
                    break;
                };
                card.face_up = true;
                self.state.zones[to.index()].push(card);
                events.push(Event::CardsMoved { from, to, count: 1 });
            }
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
                zone.role == ZoneRole::Cell
                    && self.state.zones[*index].is_empty()
                    && !(zone.vanishes && self.state.cell_gone)
            })
            .count()
    }

    /// Longest run movable to `target` with the empty cells and spare empty zones of its role.
    fn free_cell_capacity(&self, target: ZoneId) -> usize {
        // A column that waits for a King can hold no other card for a while.
        let empty = |id: ZoneId| {
            let picky = self.spec.zones[id.index()].empty_override;
            self.zone(id).is_empty() && !matches!(picky, Some(EmptyAccepts::Rank(_)))
        };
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
        // With other calls the same cards may match in the next round.
        if self.follows_course(Course::Calls) {
            return false;
        }
        let Some(stock) = self.spec.first_of(ZoneRole::Stock) else {
            return false;
        };
        let mut probe = Self {
            spec: self.spec.clone(),
            seed: self.seed,
            initial_foundation_base: self.initial_foundation_base,
            opening_goal: self.opening_goal,
            last_card: self.last_card,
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
    /// Whether the card may go into this place of a gap grid.
    fn fits_gap(&self, card: Card, to: ZoneId) -> bool {
        let Some(grid) = self.spec.gap_grid() else {
            return false;
        };
        let (first, last) = grid.ranks;
        if !self.zone(to).is_empty() {
            return false;
        }
        let (slots, columns) = (grid.slots(), usize::from(grid.columns));
        let column = to.index() % columns;
        if column == 0 && !grid.ring {
            return card.rank == first;
        }
        let at = |index: usize| self.state.zones[index % slots].first().map(|c| c.card);
        let next = |low: Card, high: Card| self.spec.follows(low.rank, high.rank);
        let left = at(to.index() + slots - 1).is_some_and(|left| match grid.fit {
            GapFit::After | GapFit::AfterOrBefore => {
                left.suit == card.suit && next(left, card)
                    || grid.ring && left.rank == last && card.rank == first
            }
            GapFit::AfterAnySuit => next(left, card),
            GapFit::Higher => left.suit == card.suit && left.rank.value() < card.rank.value(),
        });
        let has_right = grid.ring || column + 1 < columns;
        let right = grid.fit == GapFit::AfterOrBefore
            && has_right
            && at(to.index() + 1).is_some_and(|right| right.suit == card.suit && next(card, right));
        left || right
    }

    fn gap_moves(&self) -> Vec<Action> {
        let slots = self.spec.gap_grid().map_or(0, |grid| grid.slots());
        let zones = || (0..slots as u16).map(ZoneId);
        let mut out = Vec::new();
        for to in zones().filter(|&to| self.zone(to).is_empty()) {
            for from in zones() {
                let card = self.zone(from).first();
                if card.is_some_and(|c| self.fits_gap(c.card, to)) {
                    out.push(Action::Move { from, count: 1, to });
                }
            }
        }
        out
    }

    /// How many cards lie in order at the start of each row, all of one suit. In a ring
    /// each suit counts from where its first card lies.
    pub(super) fn gap_runs(&self) -> Vec<usize> {
        let Some(grid) = self.spec.gap_grid() else {
            return Vec::new();
        };
        let (slots, first) = (grid.slots(), grid.ranks.0);
        let at = |index: usize| self.state.zones[index % slots].first().map(|c| c.card);
        let run = |start: usize| {
            let suit = at(start).map(|card| card.suit);
            let ranks = self.spec.row_ranks().zip(start..);
            ranks
                .take_while(|&(rank, i)| {
                    at(i).is_some_and(|c| (Some(c.suit), c.rank) == (suit, rank))
                })
                .count()
        };
        if grid.ring {
            let start = |suit| (0..slots).find(|&i| at(i) == Some(Card { rank: first, suit }));
            let starts = Suit::ALL.into_iter().map(start);
            starts.map(|start| start.map_or(0, run)).collect()
        } else {
            (0..slots).step_by(grid.columns.into()).map(run).collect()
        }
    }

    fn actions_without_redeal(&self) -> Vec<Action> {
        if self.spec.gap_grid().is_some() {
            return self.gap_moves();
        }
        let mut out = Vec::new();
        if self.check_draw().is_ok() {
            out.push(Action::Draw);
        }
        if self.spec.is_memory() {
            return self.turns();
        }
        if let Some(rule) = self.spec.group_rule() {
            out.extend(
                self.spec
                    .zones_of(ZoneRole::Tableau)
                    .into_iter()
                    .filter(|&zone| self.check_remove(&[zone]).is_ok())
                    .map(Action::Remove),
            );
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
        if self.check_deal_row().is_ok() {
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

    fn cards_in(&self, role: ZoneRole) -> usize {
        self.piles_of(role).map(Vec::len).sum()
    }

    fn piles_of(&self, role: ZoneRole) -> impl Iterator<Item = &Vec<CardState>> {
        self.spec
            .zones
            .iter()
            .zip(&self.state.zones)
            .filter(move |(zone, _)| zone.role == role)
            .map(|(_, cards)| cards)
    }

    /// Whether every card in the tableau lies where its rank belongs.
    fn rest_is_in_place(&self) -> bool {
        self.spec
            .zones
            .iter()
            .zip(&self.state.zones)
            .filter(|(zone, _)| zone.role == ZoneRole::Tableau)
            .flat_map(|(zone, cards)| cards.iter().map(move |card| (zone, card.card.rank)))
            .all(|(zone, rank)| zone.empty_override == Some(EmptyAccepts::Rank(rank)))
    }

    /// What else decides how play can go on: the draws used, whether cards may be
    /// removed now or the last cell is gone, and how many drawn cards were placed.
    pub(super) fn flags(&self) -> [u8; 2] {
        [
            self.state.draws_used << 1 | u8::from(self.state.clearing || self.state.cell_gone),
            self.state.placed.map_or(0, |placed| placed + 1),
        ]
    }

    /// What must still go in games won by clearing something away.
    fn left_to_clear(&self) -> usize {
        match self.spec.win {
            WinRule::ZonesEmpty(role) => {
                let heads = self.spec.zones_of(role).into_iter();
                self.cards_in(role) - heads.filter(|&zone| self.keeps_head(zone)).count()
            }
            WinRule::PilesLeft { role, .. } => {
                let piles = self.piles_of(role).filter(|pile| !pile.is_empty()).count();
                piles + self.cards_in(ZoneRole::Stock) + self.cards_in(ZoneRole::Waste)
            }
            _ => 0,
        }
    }

    /// How many cards are where the win rule wants them: on the foundations,
    /// removed, cleared from the board, face up or in their place in a row.
    /// Where piles are gathered into one, each closed-up pile counts as a card.
    pub fn cards_home(&self) -> usize {
        match self.spec.win {
            WinRule::AllCardsIn(role)
            | WinRule::CountIn { role, .. }
            | WinRule::RestInPlace { role, .. } => self.cards_in(role),
            WinRule::ZonesEmpty(_) | WinRule::PilesLeft { .. } => {
                self.opening_goal.saturating_sub(self.left_to_clear())
            }
            WinRule::Gallery(_) => {
                let columns = self.spec.zones_of(ZoneRole::Tableau).into_iter();
                let settled = columns.filter(|&column| self.is_settled(column));
                let placed: usize = settled.map(|column| self.zone(column).len()).sum();
                placed + self.cards_in(ZoneRole::Foundation)
            }
            WinRule::AllFaceUp => self
                .state
                .zones
                .iter()
                .flatten()
                .filter(|card| card.face_up)
                .count(),
            WinRule::InPlace => {
                let tableau = self.spec.zones_of(ZoneRole::Tableau).into_iter();
                tableau.filter(|&zone| self.is_in_place(zone)).count()
            }
            WinRule::ColoursApart(role) => {
                let half = self.spec.zones_of(role).len() / 2;
                let right = |(i, pile): (usize, &Vec<CardState>)| {
                    let apart = |card: &&CardState| card.card.suit.is_red() == (i < half);
                    pile.iter().filter(apart).count()
                };
                self.piles_of(role).enumerate().map(right).sum()
            }
            // Points are not cards.
            WinRule::HandPoints(_) => 0,
            WinRule::SuitedGapRows(_) => self.gap_runs().into_iter().sum(),
            WinRule::SortedColumns(link) => {
                self.piles_of(ZoneRole::Tableau)
                    .filter(|pile| is_whole_run(pile, link))
                    .map(Vec::len)
                    .sum::<usize>()
                    + self.cards_in(ZoneRole::Foundation)
            }
            WinRule::FoursInColumns => self
                .piles_of(ZoneRole::Tableau)
                .filter(|pile| pile.len() == 4)
                .filter(|pile| pile.iter().all(|c| c.card.rank == pile[0].card.rank))
                .map(Vec::len)
                .sum(),
        }
    }

    pub fn is_won(&self) -> bool {
        match self.spec.win {
            WinRule::ZonesEmpty(_) => self.left_to_clear() == 0,
            WinRule::SuitedGapRows(_) => {
                let length = self.spec.row_ranks().count();
                self.gap_runs().iter().all(|&run| run == length)
            }
            WinRule::HandPoints(goal) => {
                self.hands_are_full() && self.hand_points() >= u32::from(goal)
            }
            WinRule::AllFaceUp => self.state.zones.iter().flatten().all(|c| c.face_up),
            WinRule::SortedColumns(_)
            | WinRule::FoursInColumns
            | WinRule::ColoursApart(_)
            | WinRule::Gallery(_) => {
                self.cards_home() == self.state.zones.iter().map(Vec::len).sum()
            }
            WinRule::InPlace => self.cards_home() == self.spec.zones_of(ZoneRole::Tableau).len(),
            WinRule::RestInPlace { role, count } => {
                self.cards_in(role) == usize::from(count) && self.rest_is_in_place()
            }
            WinRule::PilesLeft { role, count } => {
                let on_top = |card| {
                    let mut piles = self.piles_of(role);
                    piles.any(|pile| pile.last().is_some_and(|top| top.card == card))
                };
                self.left_to_clear() == usize::from(count) && self.last_card.is_none_or(on_top)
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

/// Whether a pile is exactly one open run of all ranks, linked like this.
fn is_whole_run(pile: &[CardState], link: Link) -> bool {
    // Where the Ace follows the King, both decks lie in one run.
    let runs = if link.rank == RankStep::AscendingWrap {
        2
    } else {
        1
    };
    pile.len() == runs * Rank::ALL.len()
        && pile[0].card.rank == link.first_of_run()
        && pile.iter().all(|card| card.face_up)
        && pile
            .windows(2)
            .all(|pair| link.holds(pair[1].card, pair[0].card))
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
        for zone in (0..self.spec.zones.len()).map(|zone| ZoneId(zone as u16)) {
            if self.check_turn_last_reserve(zone).is_ok() {
                out.push(Action::TurnLastReserve(zone));
            }
        }
        if self
            .spec
            .ordered_fans()
            .is_some_and(|batch| self.ordered_fans_change(usize::from(batch)))
            || ((self.spec.gather.is_some()
                || self.spec.rotations.is_some()
                || self.spec.shuffled_fans().is_some())
                && self.check_redeal().is_ok())
            || (out.is_empty()
                && self.spec.rotations.is_none()
                && self
                    .spec
                    .manual_redeal_limit()
                    .is_some_and(|limit| self.state.redeals_used < limit))
        {
            out.push(Action::Redeal);
        }
        // The optional privilege is not an ordinary move and never blocks a redeal.
        if self.remaining_buried_draw()
            || self.spec.plays_buried_freely() && !self.spec.open_pack_row()
            || self.open_pack().is_some()
        {
            let fans = if self.spec.loose_reserves {
                self.spec.zones_of(ZoneRole::Reserve)
            } else {
                self.spec.zones_of(ZoneRole::Tableau)
            };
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
            Action::TurnUp(zone) => self.check_turn_up(zone),
            Action::Remove(z) => self.check_remove(&[z]),
            Action::Pair(a, b) => self.check_remove(&[a, b]),
            Action::RemoveGroup(group) => self.check_group(group),
            Action::Draw => self.check_draw(),
            Action::TurnLastReserve(zone) => self.check_turn_last_reserve(zone),
            Action::Redeal => self.check_redeal(),
            Action::Fill if self.spec.has_manual_fill() => self.compaction_plan().map(|_| ()),
            Action::Fill => Err(IllegalMove::NoRule),
            Action::DealRow => self.check_deal_row(),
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
                if let Some(rule) = self.spec.gather.clone() {
                    self.redeal_gathered(&rule, &mut events);
                } else if let Some(turn) = self.spec.rotations {
                    self.rotate_columns(turn);
                } else if let Some(batch) = self.spec.ordered_fans() {
                    self.redeal_ordered_fans(usize::from(batch));
                } else if let Some((batch, _)) = self.spec.shuffled_fans() {
                    self.redeal_fans(usize::from(batch));
                } else {
                    self.redeal_gap_rows();
                }
                events.push(Event::StockRecycled);
            }
            Action::Fill => {
                let plan = self.compaction_plan()?;
                self.fill(plan, &mut events);
            }
            Action::TurnLastReserve(zone) => {
                let pile = &mut self.state.zones[zone.index()];
                if let Some((card, below)) = pile.split_last_mut() {
                    card.face_up = true;
                    events.push(Event::CardFlipped {
                        zone,
                        index: below.len() as u16,
                        face_up: true,
                    });
                }
            }
            Action::TurnUp(zone) => self.turn_up(zone, &mut events),
            Action::Draw => self.apply_checked_draw(&mut events),
            Action::Move { from, count, to } if self.spec.clock.is_some() => {
                if let Some(mut card) = self.state.zones[from.index()].pop() {
                    card.face_up = true;
                    self.state.zones[to.index()].insert(0, card);
                    self.state.active = Some(to);
                    events.push(Event::CardsMoved { from, to, count });
                }
            }
            Action::Move { from, count, to } => {
                let lower = self.zone(to).len();
                let swaps = self.changes_places(from, count, to);
                self.capture(from, to, &mut events);
                self.shift_cards(from, count, to, &mut events);
                if swaps {
                    self.finish_swap(from, to, lower, &mut events);
                }
                self.after_move(from, to, &mut events);
                if !self.spec.sides.is_empty() {
                    self.state.active = Some(from);
                }
            }
            Action::ExtractBuried { from, index, to } => {
                let card = self.state.zones[from.index()].remove(usize::from(index));
                self.state.zones[to.index()].push(card);
                self.state.buried_draw_used |= self.role(from) == Some(ZoneRole::Tableau);
                events.push(Event::CardsMoved { from, to, count: 1 });
            }
            // Handled above.
            Action::CompoundMove { .. } => {}
            Action::Remove(_) | Action::Pair(..) | Action::RemoveGroup(_) => {
                let rule = self.spec.pair.as_ref().ok_or(IllegalMove::NoRule)?;
                let mut zones = self.removed_by(action);
                let to = self
                    .home_of_removed(rule, &zones)
                    .ok_or(IllegalMove::NoRule)?;
                if rule.matching == PairMatch::CourtInSuit {
                    // The Ace goes first, so that the Jack takes the next cards.
                    zones.sort_by_key(|&zone| self.zone(zone).last().map(|top| top.card.rank));
                }
                for &from in &zones {
                    self.move_top(from, to, &mut events);
                }
                for from in zones {
                    self.flip_top(from, &mut events);
                }
                self.flip_uncovered(&mut events);
                if self.spec.compaction.is_some_and(|rule| {
                    rule.trigger == super::spec::CompactionTrigger::AfterRemoval
                }) {
                    if let Ok(plan) = self.compaction_plan() {
                        self.fill(plan, &mut events);
                    }
                }
            }
            Action::DealRow => self.apply_checked_deal_row(&mut events),
        }
        self.settle(&mut events);
        self.take_totals(&mut events);
        self.turn_crib(&mut events);
        self.refill(&mut events);
        self.wake_reserve(&mut events);
        self.wake_sleepers(&mut events);
        self.track_waste_batches(&before);
        if self.spec.removes_when_full {
            let used_up = [ZoneRole::Stock, ZoneRole::Waste]
                .into_iter()
                .all(|role| self.cards_in(role) == 0);
            let full = self.piles_of(ZoneRole::Tableau).all(|p| !p.is_empty());
            let placed = matches!(action, Action::Move { .. });
            self.state.clearing = used_up || full || self.state.clearing && !placed;
        }

        self.history.push(before);
        if self.is_won() {
            events.push(Event::Won);
        }
        Ok(events)
    }

    /// A card that was seen cannot be forgotten, so memory games have no undo.
    fn undo(&mut self) -> bool {
        !self.spec.is_memory() && self.history.undo(&mut self.state)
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

#[cfg(test)]
mod tests;
