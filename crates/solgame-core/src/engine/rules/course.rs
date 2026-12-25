//! Turns that go their own way, for the games that name a [`Course`].

use super::super::spec::{Course, EmptyAccepts, HomeOrder};
use super::{CardState, Event, Events, IllegalMove, RuleGame, ZoneId, ZoneRole};
use crate::{Card, Rank};

impl RuleGame {
    pub(super) fn follows_course(&self, course: Course) -> bool {
        self.spec.course == Some(course)
    }

    /// The rank called out for the last card that was turned, until that card goes home.
    pub fn called_rank(&self) -> Option<Rank> {
        // The card below a hit has had its own call.
        if self.state.answered {
            return None;
        }
        let called = self.state.called.checked_sub(1)?;
        Some(Rank::ALL[usize::from(called)])
    }

    /// Whether the last turn of the stock gives up, after two whole rounds in vain.
    pub(super) fn called_in_vain(&self) -> bool {
        self.follows_course(Course::Calls) && self.state.vain_rounds >= 2
    }

    /// Count a turned card, or a new round when the waste was turned over.
    pub(super) fn call_next(&mut self, new_round: bool) {
        if !self.follows_course(Course::Calls) {
            return;
        }
        if new_round {
            self.state.vain_rounds += 1;
        } else {
            self.state.answered = false;
            self.state.called = self.state.called % Rank::ALL.len() as u8 + 1;
        }
    }

    /// Where the card on `zone` goes when another one takes its place.
    fn place_for_captured(&self, zone: ZoneId) -> Option<ZoneId> {
        let card = self.zone(zone).last()?.card;
        let rule = self.rule_for(ZoneRole::Reserve, ZoneRole::Foundation)?;
        let homes = self.spec.zones_of(ZoneRole::Foundation).into_iter();
        let mut homes = homes.filter(|&home| self.check_landing(zone, card, 1, home, rule).is_ok());
        homes.next().or_else(|| {
            let mut places = self.spec.zones_of(ZoneRole::Reserve).into_iter();
            places.find(|&place| self.zone(place).is_empty())
        })
    }

    pub(super) fn check_capture(&self, from: ZoneId, to: ZoneId) -> Result<(), IllegalMove> {
        if from == to {
            return Err(IllegalMove::SameZone);
        }
        if self.zone(from).is_empty() {
            return Err(IllegalMove::Empty);
        }
        let grid = |zone: ZoneId| self.spec.zones[zone.index()].grid;
        let ((ax, ay), (bx, by)) = (grid(from), grid(to));
        let beside = ax.abs_diff(bx) + ay.abs_diff(by) == 1;
        if beside && self.place_for_captured(to).is_some() {
            Ok(())
        } else {
            Err(IllegalMove::DoesNotFit)
        }
    }

    /// Before a card moves on the grid, take away the one that lies there.
    pub(super) fn capture(&mut self, from: ZoneId, to: ZoneId, events: &mut Events) {
        let on_grid = |zone| self.role(zone) == Some(ZoneRole::Tableau);
        if !(self.follows_course(Course::Captures) && on_grid(from)) {
            return;
        }
        let place = self.place_for_captured(to).expect("checked");
        let card = self.state.zones[to.index()].pop().expect("checked");
        self.state.zones[place.index()].push(card);
        events.push(Event::CardsMoved {
            from: to,
            to: place,
            count: 1,
        });
    }

    /// What follows a move by the player.
    pub(super) fn after_move(&mut self, from: ZoneId, to: ZoneId, events: &mut Events) {
        let role = self.role(from);
        match self.spec.course {
            Some(Course::Calls) => {
                self.state.vain_rounds = 0;
                self.state.answered = true;
            }
            Some(Course::Twenties)
                if (role, self.role(to)) == (Some(ZoneRole::Waste), Some(ZoneRole::Tableau)) =>
            {
                self.state.placed = Some((self.state.placed.unwrap_or(0) + 1) % 20);
            }
            Some(Course::Replaces) if role == Some(ZoneRole::Tableau) => {
                if self.cards_in(ZoneRole::Stock) > 0 {
                    self.deal_open(from, true, events);
                }
            }
            Some(Course::Exchanges) => self.turn_next(events),
            Some(Course::Scatters) if role == Some(ZoneRole::Tableau) => {
                self.scatter(from, events);
            }
            Some(Course::ForcedCard) if role == Some(ZoneRole::Waste) => {
                for place in self.spec.zones_of(ZoneRole::Cell) {
                    if self.zone(place).is_empty() && self.has_next_card(events) {
                        self.deal_open(place, true, events);
                    }
                }
            }
            _ => {}
        }
    }

    /// Take the top cards off all columns for as long as they add up to 91.
    pub(super) fn take_totals(&mut self, events: &mut Events) {
        while self.total() == Some(91)
            && self
                .piles_of(ZoneRole::Tableau)
                .all(|pile| !pile.is_empty())
        {
            let to = self.spec.first_of(ZoneRole::Discard).expect("validated");
            for from in self.spec.zones_of(ZoneRole::Tableau) {
                let card = self.state.zones[from.index()].pop().expect("not empty");
                self.state.zones[to.index()].push(card);
                events.push(Event::CardsMoved { from, to, count: 1 });
            }
        }
    }

    /// What the top cards of all columns add up to, where that matters.
    pub fn total(&self) -> Option<u32> {
        self.follows_course(Course::Totals).then(|| {
            let tops = self
                .piles_of(ZoneRole::Tableau)
                .filter_map(|pile| pile.last());
            tops.map(|top| u32::from(top.card.rank.value())).sum()
        })
    }

    /// The card on the table that may change places now.
    pub(super) fn check_exchange(
        &self,
        from: ZoneId,
        count: u8,
        to: ZoneId,
    ) -> Result<(), IllegalMove> {
        let on_table = |zone| self.role(zone) == Some(ZoneRole::Tableau);
        if !on_table(from) || !on_table(to) {
            return Err(IllegalMove::NoRule);
        }
        if from == to {
            return Err(IllegalMove::SameZone);
        }
        let waste = self.spec.first_of(ZoneRole::Waste).expect("validated");
        let called = self.zone(waste).last().filter(|top| top.face_up);
        let grid = |zone: ZoneId| self.spec.zones[zone.index()].grid;
        let ((ax, ay), (bx, by)) = (grid(from), grid(to));
        if called.map(|top| top.card) != self.zone(from).last().map(|top| top.card) {
            Err(IllegalMove::NotPlayable)
        } else if count != 1 {
            Err(IllegalMove::CountOutOfRange)
        } else if ax != bx && ay != by {
            Err(IllegalMove::DoesNotFit)
        } else {
            Ok(())
        }
    }

    /// Turn the next card of the stock after an exchange, in a new round if need be. The
    /// last card of all is turned over, since it has had its exchange.
    fn turn_next(&mut self, events: &mut Events) {
        let waste = self.spec.first_of(ZoneRole::Waste).expect("validated");
        if self.check_draw().is_err() {
            let pile = &mut self.state.zones[waste.index()];
            let index = pile.len() - 1;
            pile[index].face_up = false;
            events.push(Event::CardFlipped {
                zone: waste,
                index: index as u16,
                face_up: false,
            });
            return;
        }
        self.apply_checked_draw(events);
        if self.zone(waste).is_empty() {
            self.apply_checked_draw(events);
        }
    }

    /// Whether this place of the table holds the card that belongs there.
    pub(super) fn is_in_place(&self, zone: ZoneId) -> bool {
        let own = self.spec.zones[zone.index()].empty_override;
        self.zone(zone)
            .last()
            .is_some_and(|top| own == Some(EmptyAccepts::Card(top.card)))
    }

    /// Whether a set that was begun in the cells has to be completed first.
    pub(super) fn waits_for_set(&self) -> bool {
        self.follows_course(Course::SetFirst) && self.cards_in(ZoneRole::Cell) > 0
    }

    /// Deal the hidden cards of this column to the others, and the next cards of the stock
    /// to the column: as many hidden ones, and one open.
    fn scatter(&mut self, column: ZoneId, events: &mut Events) {
        if self.zone(column).iter().any(|card| card.face_up) {
            return;
        }
        let mut others = self.spec.zones_of(ZoneRole::Tableau);
        others.retain(|&other| other != column);
        if self.zone(column).len() < others.len() {
            return;
        }
        for &to in &others {
            let card = self.state.zones[column.index()].pop().expect("counted");
            self.state.zones[to.index()].push(CardState {
                face_up: true,
                ..card
            });
            events.push(Event::CardsMoved {
                from: column,
                to,
                count: 1,
            });
        }
        for place in 0..=others.len() {
            if self.cards_in(ZoneRole::Stock) > 0 {
                self.deal_open(column, place == others.len(), events);
            }
        }
    }

    /// How many more drawn cards have to go to the columns before these may play again.
    pub fn still_to_place(&self) -> Option<u8> {
        if !self.follows_course(Course::Twenties) {
            return None;
        }
        let placed = self.state.placed.filter(|&placed| placed > 0)?;
        let left = self.cards_in(ZoneRole::Stock) + self.cards_in(ZoneRole::Waste);
        (left > 0).then_some(20 - placed)
    }

    pub(super) fn waits_for_twenty(&self, from: ZoneRole, to: ZoneRole) -> bool {
        (from, to) == (ZoneRole::Tableau, ZoneRole::Foundation) && self.still_to_place().is_some()
    }

    /// The cell with the next card of the stock, where only that one can be played.
    pub fn open_card(&self) -> Option<ZoneId> {
        let cell = self.spec.first_of(ZoneRole::Cell)?;
        let open = self.follows_course(Course::OpenCard) && !self.zone(cell).is_empty();
        open.then_some(cell)
    }

    pub(super) fn put_aside(&mut self, cell: ZoneId, events: &mut Events) {
        let waste = self.spec.first_of(ZoneRole::Waste).expect("checked");
        let card = self.state.zones[cell.index()].pop().expect("checked");
        self.state.zones[waste.index()].push(card);
        events.push(Event::CardsMoved {
            from: cell,
            to: waste,
            count: 1,
        });
    }

    fn has_empty_cell(&self) -> bool {
        self.piles_of(ZoneRole::Cell).any(|cell| cell.is_empty())
    }

    /// Whether a card of the columns has to go over a cell, and none is empty.
    pub(super) fn waits_for_step(&self, from: ZoneRole, to: ZoneRole) -> bool {
        self.follows_course(Course::StepsUp)
            && (from, to) == (ZoneRole::Tableau, ZoneRole::Foundation)
            && !self.has_empty_cell()
    }

    /// Whether the cells have to be filled before the next draw.
    pub(super) fn cells_come_first(&self) -> bool {
        self.follows_course(Course::StepsUp)
            && self.has_empty_cell()
            && self.state.placed.unwrap_or(0) >= 3
    }

    /// Count the draws in a row that were made with an empty cell.
    pub(super) fn count_open_draw(&mut self) {
        if self.follows_course(Course::StepsUp) {
            let gap = self.has_empty_cell();
            self.state.placed = gap.then(|| self.state.placed.unwrap_or(0) + 1);
        }
    }

    /// Turn up the top card of the first reserve while a column is empty.
    pub(super) fn wake_reserve(&mut self, events: &mut Events) {
        if !self.spec.wakes_reserves || self.piles_of(ZoneRole::Tableau).all(|p| !p.is_empty()) {
            return;
        }
        let reserves = self.spec.zones_of(ZoneRole::Reserve).into_iter();
        let mut reserves = reserves.filter(|&reserve| !self.zone(reserve).is_empty());
        let Some(zone) = reserves.next() else { return };
        let pile = &mut self.state.zones[zone.index()];
        let index = pile.len() - 1;
        if !pile[index].face_up {
            pile[index].face_up = true;
            events.push(Event::CardFlipped {
                zone,
                index: index as u16,
                face_up: true,
            });
        }
    }

    /// Whether the hidden cards of this pile wait for a foundation.
    pub(super) fn sleeps(&self, zone: ZoneId) -> bool {
        let home = self.spec.zones[zone.index()].sleeps_until;
        home.is_some_and(|(home, cards)| self.zone(home).len() < usize::from(cards))
    }

    /// Turn up the piles whose foundation has enough cards.
    pub(super) fn wake_sleepers(&mut self, events: &mut Events) {
        for index in 0..self.spec.zones.len() {
            if self.spec.zones[index].sleeps_until.is_some() {
                self.flip_top(ZoneId(index as u16), events);
            }
        }
    }

    /// Whether gaps stay open, also the one that this turn has made.
    pub(super) fn refills_no_more(&self, turn: &Events) -> bool {
        let is_home = |zone: ZoneId| self.role(zone) == Some(ZoneRole::Foundation);
        let goes_home =
            |event: &Event| matches!(*event, Event::CardsMoved { to, .. } if is_home(to));
        let opens = || self.cards_in(ZoneRole::Foundation) == 1 && turn.iter().any(goes_home);
        let one_waste = self.follows_course(Course::OpensWastes) && self.state.redeals_used == 0;
        one_waste || self.state.placed.is_some() || self.spec.refills_once && !opens()
    }

    pub(super) fn check_forced_card(&self) -> Result<(), IllegalMove> {
        if self.cards_in(ZoneRole::Waste) > 0 {
            Err(IllegalMove::DoesNotFit)
        } else if self.cards_in(ZoneRole::Stock) + self.cards_in(ZoneRole::Discard) == 0 {
            Err(IllegalMove::Empty)
        } else {
            Ok(())
        }
    }

    pub(super) fn draw_forced_card(&mut self, events: &mut Events) {
        let waste = self.spec.first_of(ZoneRole::Waste).expect("checked");
        if self.has_next_card(events) {
            self.deal_open(waste, true, events);
        }
    }

    /// Whether the stock holds a card, if need be after a shuffle of the discards.
    fn has_next_card(&mut self, events: &mut Events) -> bool {
        let stock = self.spec.first_of(ZoneRole::Stock).expect("validated");
        let discard = self.spec.first_of(ZoneRole::Discard).expect("validated");
        if self.zone(stock).is_empty() && !self.zone(discard).is_empty() {
            let mut cards = std::mem::take(&mut self.state.zones[discard.index()]);
            self.shuffle_redeal(&mut cards);
            let turned = cards.into_iter().map(|card| CardState {
                face_up: false,
                ..card
            });
            self.state.zones[stock.index()].extend(turned);
            events.push(Event::StockRecycled);
        }
        !self.zone(stock).is_empty()
    }

    /// Whether `card` may start the empty foundation `to`, where they are started
    /// column by column.
    pub(super) fn starts_next_home(&self, card: Card, to: ZoneId, homes: &[ZoneId]) -> bool {
        debug_assert_eq!(self.spec.home_order, Some(HomeOrder::ColumnByColumn));
        let first = |at: usize| self.zone(homes[at]).first().map(|first| first.card.suit);
        let Some(at) = homes.iter().position(|&home| home == to) else {
            return false;
        };
        let suit_fits = if at >= 4 {
            first(at - 4) == Some(card.suit)
        } else {
            (0..at).all(|before| first(before) != Some(card.suit))
        };
        let lower = |pile: &Vec<CardState>| {
            let top = pile.last().map(|top| top.card);
            top.is_some_and(|top| top.suit == card.suit && top.rank < card.rank)
        };
        let waits = |pile: &Vec<CardState>| {
            let top = pile.last().map(|top| top.card);
            top.is_some_and(|top| {
                top.suit == card.suit && top.rank.value() % 13 + 1 == card.rank.value()
            })
        };
        (at == 0 || first(at - 1).is_some())
            && suit_fits
            && !self.piles_of(ZoneRole::Reserve).any(lower)
            && !self.piles_of(ZoneRole::Foundation).any(waits)
    }

    /// Put the columns under the rest of the stock without a shuffle. Then the card on
    /// the waste and the next ones start the columns, and one more goes to the waste.
    pub(super) fn redeal_under_stock(&mut self) {
        let stock = self.spec.first_of(ZoneRole::Stock).expect("validated");
        let waste = self.spec.first_of(ZoneRole::Waste).expect("validated");
        let columns = self.spec.zones_of(ZoneRole::Tableau);
        let mut stream = std::mem::take(&mut self.state.zones[waste.index()]);
        stream.extend(self.state.zones[stock.index()].drain(..).rev());
        for column in &columns {
            stream.append(&mut self.state.zones[column.index()]);
        }
        let mut stream = stream.into_iter();
        for (to, card) in columns.into_iter().chain([waste]).zip(stream.by_ref()) {
            let open = CardState {
                face_up: true,
                ..card
            };
            self.state.zones[to.index()].push(open);
        }
        let rest = stream.rev().map(|card| CardState {
            face_up: false,
            ..card
        });
        self.state.zones[stock.index()].extend(rest);
        self.state.redeals_used = self.state.redeals_used.saturating_add(1);
    }
}
