//! Validation and execution of manual redeals for gap rows and fans.

use super::super::spec::{
    DealRowWidth, DealStep, GatherFaces, GatherOrder, GatherRule, Rotation, Turned,
};
use super::opening::shuffle;
use super::{CardState, Events, IllegalMove, RuleGame, ZoneRole};

impl RuleGame {
    pub(super) fn check_redeal(&self) -> Result<(), IllegalMove> {
        if let Some(batch) = self.spec.ordered_fans() {
            return if self.ordered_fans_change(usize::from(batch)) {
                Ok(())
            } else {
                Err(IllegalMove::NotPlayable)
            };
        }
        if !self.spec.has_manual_redeal() {
            return Err(IllegalMove::NoRule);
        }
        let limit = self.spec.manual_redeal_limit();
        if limit.is_some_and(|limit| self.state.redeals_used >= limit) {
            return Err(IllegalMove::NoRedeals);
        }
        if self.spec.rotations.is_some() {
            let columns = self.spec.zones_of(ZoneRole::Tableau);
            return if columns.iter().any(|&column| self.zone(column).len() > 1) {
                Ok(())
            } else {
                Err(IllegalMove::NotPlayable)
            };
        }
        if let Some(rule) = &self.spec.gather {
            let stock = self
                .spec
                .first_of(ZoneRole::Stock)
                .ok_or(IllegalMove::NoRule)?;
            if rule.order == GatherOrder::UnderStock {
                let waste = self.cards_in(ZoneRole::Waste);
                return if waste == 0 && !self.zone(stock).is_empty() {
                    Err(IllegalMove::NotPlayable)
                } else {
                    Ok(())
                };
            }
            // The rows of this round come first.
            if self.draws_left().is_some_and(|left| left > 0) {
                return Err(IllegalMove::NotPlayable);
            }
            // A card that waits beside the stock has to be played first.
            let waiting = self
                .spec
                .first_of(ZoneRole::Waste)
                .is_some_and(|waste| !self.zone(waste).is_empty());
            return if rule.with_stock || self.zone(stock).is_empty() && !waiting {
                Ok(())
            } else {
                Err(IllegalMove::NotPlayable)
            };
        }
        // Fans can be shuffled at any time; the loose cards of a gap grid have to wait.
        if self.spec.shuffled_fans().is_none() && !self.actions_without_redeal().is_empty() {
            return Err(IllegalMove::NotPlayable);
        }
        Ok(())
    }

    /// Mix the cards that are not in order yet. Each row gets one gap, right after the
    /// cards that stay.
    pub(super) fn redeal_gap_rows(&mut self) {
        let Some(grid) = self.spec.gap_grid() else {
            return;
        };
        let columns = usize::from(grid.columns);
        let mut loose = Vec::new();
        let mut targets = Vec::new();
        for (row, prefix) in self.gap_runs().into_iter().enumerate() {
            for column in prefix..columns {
                let index = row * columns + column;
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

    pub(super) fn shuffle_redeal(&mut self, loose: &mut [CardState]) {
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

    pub(super) fn redeal_gathered(&mut self, rule: &GatherRule, events: &mut Events) {
        if rule.order == GatherOrder::UnderStock {
            return self.redeal_under_stock();
        }
        if matches!(
            rule.order,
            GatherOrder::OneColumn | GatherOrder::OneColumnFromLeft
        ) {
            return self.redeal_one_column(rule.order == GatherOrder::OneColumnFromLeft);
        }
        self.state.draws_used = 0;
        let Some(stock) = self.spec.first_of(ZoneRole::Stock) else {
            return;
        };
        let columns = self.spec.zones_of(ZoneRole::Tableau);
        let cells = if rule.cells {
            self.spec.zones_of(ZoneRole::Cell)
        } else {
            Vec::new()
        };
        let mut gathered = Vec::new();
        let mut picked = columns.clone();
        if matches!(
            rule.order,
            GatherOrder::RowsFromRight | GatherOrder::RowsFromTop
        ) {
            picked.reverse();
        }
        let hides = self.spec.deal_row.map(|row| row.width) == Some(DealRowWidth::BetweenReserves);
        if hides {
            let reserves = self.spec.zones_of(ZoneRole::Reserve);
            picked.splice(0..0, reserves.into_iter().rev());
        }
        for &pile in cells.iter().chain(&picked) {
            if rule.order == GatherOrder::RowsFromTop {
                self.state.zones[pile.index()].reverse();
            }
            gathered.append(&mut self.state.zones[pile.index()]);
        }
        if rule.with_stock {
            gathered.append(&mut self.state.zones[stock.index()]);
        }
        if rule.shuffled {
            self.shuffle_redeal(&mut gathered);
        } else {
            self.state.redeals_used = self.state.redeals_used.saturating_add(1);
        }
        let mut targets = Vec::new();
        match rule.order {
            GatherOrder::Rows | GatherOrder::RowsFromRight | GatherOrder::RowsFromTop => {
                let mut rows = |heights: &[u8]| {
                    for row in 0..heights.iter().copied().max().unwrap_or(0) {
                        let reached = columns.iter().zip(heights);
                        targets.extend(reached.filter(|(_, &h)| row < h).map(|(&z, _)| z));
                    }
                };
                if let GatherFaces::Under(hidden) = &rule.faces {
                    rows(hidden);
                    let above = rule.heights.iter().zip(hidden);
                    rows(&above.map(|(all, under)| all - under).collect::<Vec<_>>());
                } else {
                    rows(&rule.heights);
                }
            }
            // Redealt above.
            GatherOrder::UnderStock | GatherOrder::OneColumn | GatherOrder::OneColumnFromLeft => {}
            GatherOrder::Columns => {
                for (&column, &height) in columns.iter().zip(&rule.heights) {
                    targets.extend(std::iter::repeat_n(column, height.into()));
                }
            }
        }
        targets.extend(cells);
        let whole_rows = gathered.len() / columns.len();
        let mut cards = gathered.into_iter();
        for (target, mut card) in targets.into_iter().zip(cards.by_ref()) {
            card.face_up = true;
            self.state.zones[target.index()].push(card);
        }
        for (i, column) in columns.into_iter().enumerate() {
            let pile = &mut self.state.zones[column.index()];
            if let Some(rank) = rule.first {
                pile.sort_by_key(|card| card.card.rank != rank);
            }
            let above = pile.len().saturating_sub(1);
            let hidden = match &rule.faces {
                GatherFaces::Open => 0,
                GatherFaces::LastOpen => above,
                GatherFaces::Alternating => 0,
                GatherFaces::Under(hidden) => above.min(hidden[i].into()),
            };
            for card in &mut pile[..hidden] {
                card.face_up = false;
            }
            if rule.faces == GatherFaces::Alternating {
                for (row, card) in pile.iter_mut().enumerate() {
                    card.face_up = row >= whole_rows || (whole_rows - row) % 2 == 1;
                }
            }
        }
        // The next card dealt from a stock is its last one.
        self.state.zones[stock.index()].extend(cards.rev().map(|card| CardState {
            face_up: false,
            ..card
        }));
        if hides {
            self.apply_checked_deal_row(events);
        }
    }

    /// Deal one column out over the others, from its own place on.
    fn redeal_one_column(&mut self, from_left: bool) {
        let columns = self.spec.zones_of(ZoneRole::Tableau);
        let turn = usize::from(self.state.redeals_used) % columns.len();
        self.state.redeals_used = self.state.redeals_used.saturating_add(1);
        let own = if from_left {
            turn
        } else {
            columns.len() - 1 - turn
        };
        let cards = std::mem::take(&mut self.state.zones[columns[own].index()]);
        for (card, to) in cards.into_iter().zip(columns.iter().cycle().skip(own)) {
            self.state.zones[to.index()].push(card);
        }
    }

    /// Move the bottom card of every column to its top, in place.
    pub(super) fn rotate_columns(&mut self, turn: Rotation) {
        self.state.redeals_used += 1;
        for column in self.spec.zones_of(ZoneRole::Tableau) {
            let cards = &mut self.state.zones[column.index()];
            if !cards.is_empty() {
                match turn.moves {
                    Turned::BottomToTop => cards.rotate_left(1),
                    Turned::TopToBottom => cards.rotate_right(1),
                }
            }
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
        let top_first = self.spec.deal.iter().any(|step| {
            matches!(
                step,
                DealStep::OrderedFans {
                    top_first: true,
                    ..
                }
            )
        });
        let fans = self.spec.zones_of(ZoneRole::Tableau);
        let mut loose = Vec::new();
        for &fan in &fans {
            let pile = &mut self.state.zones[fan.index()];
            if top_first {
                pile.reverse();
            }
            loose.append(pile);
        }
        // The global stream and batch order are as gathered, but stored piles
        // are bottom-first. This deliberately does not touch the finite counter.
        for (fan, cards) in fans.into_iter().zip(loose.chunks(batch)) {
            let pile = &mut self.state.zones[fan.index()];
            pile.extend_from_slice(cards);
            if top_first {
                pile.reverse();
            }
        }
    }
}
