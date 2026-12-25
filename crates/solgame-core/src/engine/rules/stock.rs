//! Stock-to-waste draws, recycling, the visible waste fan, and stock-row deals.

use std::cmp::Ordering;

use super::super::spec::{Course, DealRowWidth, Link};
use super::{CardState, Event, Events, IllegalMove, RuleGame, Snapshot, ZoneId, ZoneRole};
use crate::Rank;

impl RuleGame {
    /// How many cards the next draw turns, unless the stock holds fewer.
    pub fn cards_per_draw(&self) -> u8 {
        self.spec
            .stock
            .map_or(1, |policy| policy.draw_after(self.state.redeals_used))
    }

    /// How many waste cards are shown fanned: the cards of the newest stock draw
    /// that are still there (draw-three games), never an older draw's cards. One
    /// for draw-one games, and at most the whole waste.
    pub fn waste_fan(&self) -> usize {
        let Some(waste) = self.spec.first_of(ZoneRole::Waste) else {
            return 0;
        };
        let len = self.state.zones[waste.index()].len();
        let draw = usize::from(self.cards_per_draw());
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
    pub(super) fn track_waste_batches(&mut self, before: &Snapshot) {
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

    pub(super) fn check_draw(&self) -> Result<(), IllegalMove> {
        let policy = self.spec.stock.ok_or(IllegalMove::NoStock)?;
        if self.waits_for_opening(ZoneRole::Stock, ZoneRole::Waste) {
            return Err(IllegalMove::NotPlayable);
        }
        if self.follows_course(Course::ForcedCard) {
            return self.check_forced_card();
        }
        let stock = self
            .spec
            .first_of(ZoneRole::Stock)
            .ok_or(IllegalMove::NoStock)?;
        let waste = self
            .spec
            .first_of(ZoneRole::Waste)
            .ok_or(IllegalMove::NoStock)?;
        if self.draws_left() == Some(0) {
            return Err(IllegalMove::NoRedeals);
        }
        let draw = usize::from(self.cards_per_draw()).min(self.zone(stock).len());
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
        match policy.redeal_limit() {
            _ if self.called_in_vain() => Err(IllegalMove::NoRedeals),
            Some(limit) if self.state.redeals_used >= limit => Err(IllegalMove::NoRedeals),
            _ => Ok(()),
        }
    }

    /// How often the player may still draw, where that is limited.
    pub fn draws_left(&self) -> Option<u8> {
        let most = self.spec.most_draws?;
        Some(most.saturating_sub(self.state.draws_used))
    }

    pub(super) fn apply_checked_draw(&mut self, events: &mut Events) {
        if self.spec.most_draws.is_some() {
            self.state.draws_used += 1;
        }
        if self.follows_course(Course::ForcedCard) {
            return self.draw_forced_card(events);
        }
        let draw = usize::from(self.cards_per_draw());
        let stock = self.spec.first_of(ZoneRole::Stock).expect("checked");
        self.call_next(self.zone(stock).is_empty());
        let waste = self.spec.first_of(ZoneRole::Waste).expect("checked");
        let short = self.columns_to_top_up();
        if !short.is_empty() {
            for to in short {
                if !self.zone(stock).is_empty() {
                    self.deal_open(to, true, events);
                }
            }
            return;
        }
        let zones = &mut self.state.zones;
        if zones[stock.index()].is_empty() {
            let cards: Vec<_> = zones[waste.index()].drain(..).rev().collect();
            // A stock whose top card can be paired lies open.
            let open = self
                .spec
                .pair
                .as_ref()
                .is_some_and(|rule| rule.from.contains(&ZoneRole::Stock));
            zones[stock.index()]
                .extend(cards.into_iter().map(|c| CardState { face_up: open, ..c }));
            self.state.redeals_used = self.state.redeals_used.saturating_add(1);
            events.push(Event::StockRecycled);
        } else {
            let n = zones[stock.index()].len().min(draw);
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

    /// Whether the next stock row is instead a turn of the wastes: the stock is
    /// empty and a redeal is left.
    pub fn turns_wastes_next(&self) -> bool {
        let empty = |role| {
            let zones = self.spec.zones_of(role);
            zones.into_iter().all(|zone| self.zone(zone).is_empty())
        };
        self.spec
            .deal_row
            .is_some_and(|row| self.state.redeals_used < row.redeals)
            && empty(ZoneRole::Stock)
            && !empty(ZoneRole::Waste)
    }

    pub(super) fn check_deal_row(&self) -> Result<(), IllegalMove> {
        if self.rounds_left().is_some() {
            return self.check_round();
        }
        let rule = self.spec.deal_row.ok_or(IllegalMove::NoStock)?;
        let first = self.spec.first_of(rule.to);
        let full = |zone: ZoneId| {
            let room = self.spec.zones[zone.index()].capacity;
            room.is_some_and(|room| self.zone(zone).len() >= usize::from(room))
        };
        if rule.width == DealRowWidth::FirstOnly && first.is_some_and(full) {
            return Err(IllegalMove::DoesNotFit);
        }
        if self.turns_wastes_next() {
            return Ok(());
        }
        self.deal_row_plan().map(|_| ())
    }

    /// Turn every waste over and put them on each other, the first one on top.
    fn turn_wastes(&mut self, events: &mut Events) {
        let stock = self.spec.first_of(ZoneRole::Stock).expect("checked");
        for waste in self.spec.zones_of(ZoneRole::Waste).into_iter().rev() {
            let cards = std::mem::take(&mut self.state.zones[waste.index()]);
            let turned = cards.into_iter().rev();
            self.state.zones[stock.index()].extend(turned.map(|card| CardState {
                face_up: false,
                ..card
            }));
        }
        self.state.redeals_used += 1;
        events.push(Event::StockRecycled);
    }

    /// Whether an open run that starts with a King reaches the end of this zone.
    fn ends_in_king_run(&self, zone: ZoneId, link: Link) -> bool {
        let cards = self.zone(zone);
        let linked =
            |i: &usize| *i + 1 == cards.len() || link.holds(cards[*i + 1].card, cards[*i].card);
        (0..cards.len())
            .rev()
            .take_while(|i| cards[*i].face_up && linked(i))
            .any(|i| cards[i].card.rank == Rank::King)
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
        if self.draws_left() == Some(0) {
            return Err(IllegalMove::NoRedeals);
        }
        let mut targets = self.spec.zones_of(rule.to);
        if rule.width == DealRowWidth::OccupiedOnly {
            let first = targets.first().copied();
            targets.retain(|&zone| !self.zone(zone).is_empty());
            if targets.is_empty() {
                targets.extend(first);
            }
        }
        if rule.width == DealRowWidth::EmptyFirst
            && targets.iter().any(|&zone| self.zone(zone).is_empty())
        {
            targets.retain(|&zone| self.zone(zone).is_empty());
        }
        if rule.width == DealRowWidth::FirstOnly {
            targets.truncate(1);
        }
        if let DealRowWidth::GapsThenRow(length) = rule.width {
            let in_use = self.zones_in_use(rule.to);
            let next = targets.split_off(in_use.len());
            targets.retain(|&zone| self.zone(zone).is_empty());
            if targets.is_empty() {
                targets.extend(next.into_iter().take(length.into()));
            }
            if targets.is_empty() {
                return Err(IllegalMove::DoesNotFit);
            }
        }
        if rule.width == DealRowWidth::BetweenReserves && self.redeal_is_left() {
            let reserves = self.spec.zones_of(ZoneRole::Reserve);
            targets.splice(0..0, reserves.first().copied());
            targets.extend(reserves.last());
        }
        if let DealRowWidth::SkipKingRuns(link) = rule.width {
            targets.retain(|&zone| !self.ends_in_king_run(zone, link));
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
            .count(remaining, targets.len() * usize::from(rule.per_pile))
            .ok_or(IllegalMove::Empty)?;
        let must_be_filled = match self.spec.gallery() {
            Some(_) => self.spec.zones_of(ZoneRole::Tableau),
            None => targets.clone(),
        };
        if rule.require_no_empty && must_be_filled.iter().any(|&t| self.zone(t).is_empty()) {
            return Err(IllegalMove::BlockedByEmptyZone);
        }
        let each = usize::from(rule.per_pile);
        let mut dealt: Vec<_> = targets
            .into_iter()
            .flat_map(|zone| std::iter::repeat_n(zone, each))
            .collect();
        dealt.truncate(count);
        Ok((stock, dealt))
    }

    pub(super) fn apply_checked_deal_row(&mut self, events: &mut Events) {
        if self.rounds_left().is_some() {
            return self.deal_round(events);
        }
        if self.turns_wastes_next() {
            return self.turn_wastes(events);
        }
        let (stock, targets) = self.deal_row_plan().expect("checked");
        if self.spec.most_draws.is_some() {
            self.state.draws_used += 1;
        }
        for to in targets {
            let mut c = self.state.zones[stock.index()].pop().expect("checked");
            let hidden = self.spec.deal_row.map(|row| row.width)
                == Some(DealRowWidth::BetweenReserves)
                && self.role(to) == Some(ZoneRole::Reserve);
            c.face_up = !hidden;
            self.state.zones[to.index()].push(c);
            events.push(Event::CardsMoved {
                from: stock,
                to,
                count: 1,
            });
        }
        if self.spec.loose_reserves && self.zone(stock).is_empty() {
            for reserve in self.spec.zones_of(ZoneRole::Reserve) {
                for card in &mut self.state.zones[reserve.index()] {
                    card.face_up = true;
                }
            }
        }
    }

    fn redeal_is_left(&self) -> bool {
        let limit = self.spec.manual_redeal_limit();
        limit.is_none_or(|limit| self.state.redeals_used < limit)
    }

    /// The columns that the stock has to fill up before it turns a card, in the order
    /// in which they get cards.
    fn columns_to_top_up(&self) -> Vec<ZoneId> {
        const HEIGHT: usize = 3;
        if !self.follows_course(Course::TopsUp) {
            return Vec::new();
        }
        let columns = self.spec.zones_of(ZoneRole::Tableau);
        let rows = (0..HEIGHT).flat_map(|round| {
            let short = move |&&zone: &&ZoneId| self.zone(zone).len() + round < HEIGHT;
            columns.iter().filter(short).copied().collect::<Vec<_>>()
        });
        rows.collect()
    }
}
