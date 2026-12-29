//! Which open cards belong on a pile, also those that other cards still cover.

use super::super::spec::{Course, MaxRun, PairReach};
use super::{Action, Game as _, RuleGame, ZoneId, ZoneRole};
use crate::Card;

/// An open card that the rules let onto the pile asked about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fit {
    pub zone: ZoneId,
    pub index: usize,
    /// Whether it can go there now, with the cards that lie on it.
    pub now: bool,
}

impl RuleGame {
    /// Whether the rules ever let a card onto `to` by hand.
    pub fn takes_cards(&self, to: ZoneId) -> bool {
        let Some(role) = self.role(to) else {
            return false;
        };
        self.spec.clock.is_none()
            && !self.spec.is_memory()
            && ((self.spec.gap_grid().is_some() || self.follows_course(Course::Exchanges))
                && role == ZoneRole::Tableau
                || self.spec.rules.iter().any(|rule| rule.to == role)
                || self
                    .spec
                    .pair
                    .as_ref()
                    .is_some_and(|pair| pair.from.contains(&role)))
    }

    /// Every open card in the other piles that fits on `to`, or that pairs with
    /// the card on top of it. Where any card at all may go, or where distance
    /// decides, only those that can go now.
    pub fn fitting(&self, to: ZoneId) -> Vec<Fit> {
        if !self.takes_cards(to) {
            return Vec::new();
        }
        let takes_anything = self.zone(to).is_empty()
            && self
                .vacancy(to)
                .is_some_and(|vacancy| vacancy.rank.is_none() && vacancy.suit.is_none());
        let near_only = self.spec.reach.is_some()
            || self
                .spec
                .pair
                .as_ref()
                .is_some_and(|pair| pair.reach != PairReach::Any);
        let only_now = takes_anything || near_only;
        (0..self.spec.zones.len())
            .map(|zone| ZoneId(zone as u16))
            .filter(|&zone| zone != to)
            .flat_map(|zone| {
                self.zone(zone)
                    .iter()
                    .enumerate()
                    .filter(|(_, card)| card.face_up)
                    .map(move |(index, card)| (zone, index, card.card))
            })
            .filter_map(|(zone, index, card)| {
                let now = self.goes_now(zone, index, to);
                (now || !only_now && self.would_fit(zone, index, card, to)).then_some(Fit {
                    zone,
                    index,
                    now,
                })
            })
            .collect()
    }

    /// Whether `from` is a full cell, where the question is not which cards fit
    /// there but where its own card can go.
    pub fn is_full_cell(&self, from: ZoneId) -> bool {
        self.role(from) == Some(ZoneRole::Cell)
            && self.zone(from).last().is_some_and(|top| top.face_up)
            && self.spec.zones[from.index()].capacity.map(usize::from)
                == Some(self.zone(from).len())
            && !self
                .spec
                .pair
                .as_ref()
                .is_some_and(|pair| pair.from.contains(&ZoneRole::Cell))
    }

    /// Whether the question about this card is where it can go, not which cards
    /// fit on its pile: a card in a full cell, or an open one inside a column.
    pub fn asks_for_landings(&self, from: ZoneId, index: usize) -> bool {
        self.is_full_cell(from)
            || self.role(from) == Some(ZoneRole::Tableau)
                && index + 1 < self.zone(from).len()
                && self.zone(from)[index].face_up
                && !self.moves_whole_piles(from, from)
    }

    /// Every place outside the cells that takes the card at `index` in `from`,
    /// with the cards that lie on it: empty piles (index 0), top cards, and open
    /// cards in the columns that other cards still cover. A card that cannot
    /// leave its column yet shows the places that would take it alone.
    pub fn landings(&self, from: ZoneId, index: usize) -> Vec<Fit> {
        let Some(card) = self.zone(from).get(index).filter(|card| card.face_up) else {
            return Vec::new();
        };
        let card = card.card;
        let buried = index + 1 < self.zone(from).len();
        let mut fits = Vec::new();
        // The same table, where the cards on top of a column can be taken off.
        let mut bared = Self {
            spec: self.spec.clone(),
            seed: self.seed,
            initial_foundation_base: self.initial_foundation_base,
            opening_goal: self.opening_goal,
            last_card: self.last_card,
            state: self.state.clone(),
            history: crate::History::new(),
        };
        for zone in (0..self.spec.zones.len()).map(|zone| ZoneId(zone as u16)) {
            let role = self.role(zone);
            if zone == from || role == Some(ZoneRole::Cell) {
                continue;
            }
            let cards = self.zone(zone);
            let last = cards.len().saturating_sub(1);
            let now = self.goes_now(from, index, zone);
            if now {
                fits.push(Fit {
                    zone,
                    index: last,
                    now: true,
                });
            }
            if self.spec.reach.is_some() {
                continue;
            }
            // The open cards of a column are all tried below.
            let takes_later = role != Some(ZoneRole::Tableau) || cards.is_empty();
            if !now && buried && takes_later && self.would_fit(from, index, card, zone) {
                fits.push(Fit {
                    zone,
                    index: last,
                    now: false,
                });
            }
            if role != Some(ZoneRole::Tableau) {
                continue;
            }
            // The top card itself can lie under another pile.
            let later = if now { last } else { cards.len() };
            for covered in (0..later).rev().filter(|&at| cards[at].face_up) {
                bared.state.zones[zone.index()].truncate(covered + 1);
                if bared.would_fit(from, index, card, zone) {
                    fits.push(Fit {
                        zone,
                        index: covered,
                        now: false,
                    });
                }
            }
            bared.state.zones[zone.index()].clone_from(&self.state.zones[zone.index()]);
        }
        fits
    }

    fn goes_now(&self, from: ZoneId, index: usize, to: ZoneId) -> bool {
        let count = self.zone(from).len() - index;
        let whole_pile = self.moves_whole_piles(from, to);
        // A whole pile is known by its top card.
        let count = match (whole_pile, count) {
            (true, 1) => self.zone(from).len(),
            (true, _) => return false,
            (false, count) => count,
        };
        let Ok(count) = u8::try_from(count) else {
            return false;
        };
        self.can_apply(Action::Move { from, count, to })
            || self.can_apply(Action::CompoundMove { from, count, to })
            || count == 1 && self.can_apply(Action::Pair(from, to))
            || u16::try_from(index)
                .is_ok_and(|index| self.can_apply(Action::ExtractBuried { from, index, to }))
    }

    fn moves_whole_piles(&self, from: ZoneId, to: ZoneId) -> bool {
        self.role(from)
            .zip(self.role(to))
            .and_then(|(from, to)| self.rule_for(from, to))
            .is_some_and(|rule| {
                matches!(rule.max_run, MaxRun::WholePile | MaxRun::WholeRunOfSeveral)
            })
    }

    /// Whether `card` alone would fit if nothing lay on it.
    fn would_fit(&self, from: ZoneId, index: usize, card: Card, to: ZoneId) -> bool {
        let (Some(from_role), Some(to_role)) = (self.role(from), self.role(to)) else {
            return false;
        };
        if let Some(pair) = &self.spec.pair {
            if pair.from.contains(&from_role) && pair.from.contains(&to_role) {
                return self
                    .zone(to)
                    .last()
                    .is_some_and(|top| top.face_up && pair.matching.holds(card, top.card));
            }
        }
        if self.moves_whole_piles(from, to) && index + 1 != self.zone(from).len() {
            return false;
        }
        self.rule_for(from_role, to_role)
            .filter(|rule| match rule.max_run {
                MaxRun::WholeRun => index == 0,
                // Nothing lies on such a run: it goes now, or it is too short.
                MaxRun::WholeRunOfSeveral => false,
                _ => true,
            })
            .is_some_and(|rule| self.check_landing(from, card, 1, to, rule).is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::registry;
    use super::*;

    /// Random play in every game: whatever can go now is listed as such, nothing
    /// else is, and no face-down card is ever given away.
    #[test]
    fn the_list_agrees_with_the_legal_moves_of_every_game() {
        for entry in registry::entries() {
            let mut game = entry.start(3).unwrap();
            let mut pick = 7;
            for _ in 0..25 {
                let actions = game.legal_actions();
                for to in (0..game.spec().zones.len()).map(|zone| ZoneId(zone as u16)) {
                    let fits = game.fitting(to);
                    for fit in &fits {
                        assert!(game.zone(fit.zone)[fit.index].face_up);
                        assert_ne!(fit.zone, to);
                    }
                    if game.spec().clock.is_some() {
                        continue;
                    }
                    for action in &actions {
                        let from = match *action {
                            Action::Move { from, to: end, .. } if end == to => from,
                            Action::Pair(a, b) if b == to => a,
                            Action::Pair(a, b) if a == to => b,
                            _ => continue,
                        };
                        // Rows of gaps list the bare card the gap asks for.
                        assert!(
                            fits.iter().any(|fit| fit.now && fit.zone == from),
                            "{}: {action:?}",
                            entry.id().as_str()
                        );
                    }
                }
                if actions.is_empty() {
                    break;
                }
                pick = (pick * 7919 + 13) % 1_000_003;
                game.apply(actions[pick % actions.len()]).unwrap();
            }
        }
    }

    #[test]
    fn covered_cards_fit_but_not_yet() {
        let mut covered = 0;
        for seed in 0..20 {
            let game = registry::lookup_str("freecell")
                .unwrap()
                .start(seed)
                .unwrap();
            for to in game.spec().zones_of(ZoneRole::Tableau) {
                let top = game.zone(to).last().unwrap().card;
                let fits = game.fitting(to);
                // Both cards one lower in the other colour, unless in this column.
                let own = game
                    .zone(to)
                    .iter()
                    .filter(|c| {
                        c.card.rank.value() + 1 == top.rank.value()
                            && c.card.suit.is_red() != top.suit.is_red()
                    })
                    .count();
                let expected = if top.rank == crate::Rank::Ace {
                    0
                } else {
                    2 - own
                };
                assert_eq!(fits.len(), expected, "deal {seed}: {top:?}");
                covered += fits.iter().filter(|fit| !fit.now).count();
            }
            // Any card may go to a cell, so only those that can go now light up.
            let cell = game.spec().first_of(ZoneRole::Cell).unwrap();
            let fits = game.fitting(cell);
            assert!(fits.len() == 8 && fits.iter().all(|fit| fit.now));
        }
        assert!(covered > 100);
    }

    #[test]
    fn a_card_in_a_cell_shows_every_open_card_it_can_lie_on() {
        let (mut now, mut covered) = (0, 0);
        for seed in 0..20 {
            let entry = registry::lookup_str("freecell").unwrap();
            let mut game = entry.start(seed).unwrap();
            let cell = game.spec().first_of(ZoneRole::Cell).unwrap();
            assert!(!game.is_full_cell(cell));
            let columns = game.spec().zones_of(ZoneRole::Tableau);
            let from = columns[seed as usize % columns.len()];
            game.apply(Action::Move {
                from,
                count: 1,
                to: cell,
            })
            .unwrap();
            assert!(game.is_full_cell(cell));
            let held = game.zone(cell)[0].card;
            let fits: Vec<_> = game
                .landings(cell, 0)
                .into_iter()
                .filter(|fit| columns.contains(&fit.zone))
                .collect();
            // Both cards one higher in the other colour, wherever they lie.
            let expected = if held.rank == crate::Rank::King { 0 } else { 2 };
            assert_eq!(fits.len(), expected, "deal {seed}: {held:?}");
            for fit in fits {
                let pile = game.zone(fit.zone);
                let under = pile[fit.index].card;
                assert_eq!(under.rank.value(), held.rank.value() + 1);
                assert_ne!(under.suit.is_red(), held.suit.is_red());
                assert_eq!(fit.now, fit.index + 1 == pile.len());
                if fit.now {
                    now += 1;
                } else {
                    covered += 1;
                }
            }
        }
        assert!(now > 0 && covered > 0, "{now} {covered}");
    }

    #[test]
    fn a_card_inside_a_column_shows_every_place_it_can_go() {
        let entry = registry::lookup_str("triple-russian").unwrap();
        let (mut now, mut later) = (0, 0);
        for seed in 0..5 {
            let game = entry.start(seed).unwrap();
            let columns = game.spec().zones_of(ZoneRole::Tableau);
            for &from in &columns {
                let pile = game.zone(from);
                assert!(!game.asks_for_landings(from, pile.len() - 1));
                for (index, held) in pile.iter().enumerate().take(pile.len() - 1) {
                    assert_eq!(game.asks_for_landings(from, index), held.face_up);
                    if !held.face_up {
                        continue;
                    }
                    let mut fits: Vec<_> = game
                        .landings(from, index)
                        .into_iter()
                        .filter(|fit| columns.contains(&fit.zone))
                        .map(|fit| (fit.zone, fit.index, fit.now))
                        .collect();
                    fits.sort();
                    // Every open card one higher in the same suit, in other columns.
                    let mut expected = Vec::new();
                    for &zone in columns.iter().filter(|&&zone| zone != from) {
                        let cards = game.zone(zone);
                        for (at, under) in cards.iter().enumerate() {
                            if under.face_up
                                && under.card.suit == held.card.suit
                                && under.card.rank.value() == held.card.rank.value() + 1
                            {
                                expected.push((zone, at, at + 1 == cards.len()));
                            }
                        }
                    }
                    expected.sort();
                    assert_eq!(fits, expected, "deal {seed}: {held:?}");
                    now += fits.iter().filter(|fit| fit.2).count();
                    later += fits.iter().filter(|fit| !fit.2).count();
                }
            }
        }
        assert!(now > 0 && later > 0, "{now} {later}");
    }

    /// In every game, each move of cards from inside a column is lit as a place.
    #[test]
    fn places_for_inner_cards_agree_with_the_legal_moves_of_every_game() {
        let mut moves = 0;
        for entry in registry::entries() {
            let mut game = entry.start(3).unwrap();
            let mut pick = 7;
            for _ in 0..25 {
                let actions = game.legal_actions();
                for action in &actions {
                    let (Action::Move { from, count, to }
                    | Action::CompoundMove { from, count, to }) = *action
                    else {
                        continue;
                    };
                    let index = game.zone(from).len() - usize::from(count);
                    if !game.asks_for_landings(from, index)
                        || game.is_full_cell(from)
                        || game.role(to) == Some(ZoneRole::Cell)
                    {
                        continue;
                    }
                    let fits = game.landings(from, index);
                    assert!(
                        fits.iter().any(|fit| fit.now && fit.zone == to),
                        "{}: {action:?}",
                        entry.id().as_str()
                    );
                    moves += 1;
                }
                if actions.is_empty() {
                    break;
                }
                pick = (pick * 7919 + 13) % 1_000_003;
                game.apply(actions[pick % actions.len()]).unwrap();
            }
        }
        assert!(moves > 1000, "{moves}");
    }

    #[test]
    fn a_covered_card_shows_its_partner_in_the_reserve() {
        let mut partners = 0;
        for seed in 0..5 {
            let game = registry::lookup_str("nestor").unwrap().start(seed).unwrap();
            for from in game.spec().zones_of(ZoneRole::Tableau) {
                let pile = game.zone(from);
                for (index, held) in pile.iter().enumerate().take(pile.len() - 1) {
                    let fits = game.landings(from, index);
                    for zone in game.spec().zones_of(ZoneRole::Reserve) {
                        let pairs = game
                            .zone(zone)
                            .last()
                            .is_some_and(|top| top.card.rank == held.card.rank);
                        let shown = fits.iter().any(|fit| fit.zone == zone && !fit.now);
                        assert_eq!(shown, pairs, "deal {seed}: {held:?}");
                        partners += usize::from(pairs);
                    }
                }
            }
        }
        assert!(partners > 0);
    }

    #[test]
    fn a_covered_card_shows_the_foundation_it_goes_to_once_free() {
        let entry = registry::lookup_str("freecell").unwrap();
        let game = entry.start(1).unwrap();
        let homes = game.spec().zones_of(ZoneRole::Foundation);
        for from in game.spec().zones_of(ZoneRole::Tableau) {
            let pile = game.zone(from);
            for (index, held) in pile.iter().enumerate().take(pile.len() - 1) {
                let fits = game.landings(from, index);
                let home = fits.iter().filter(|fit| homes.contains(&fit.zone));
                assert_eq!(home.clone().count() > 0, held.card.rank == crate::Rank::Ace);
                assert!(home.clone().all(|fit| !fit.now));
            }
        }
    }

    #[test]
    fn a_card_under_another_pile_is_shown_for_a_card_in_a_cell() {
        let mut shown = 0;
        for seed in 0..10 {
            let entry = registry::lookup_str("sarlacc").unwrap();
            let mut game = entry.start(seed).unwrap();
            let cell = game.spec().first_of(ZoneRole::Cell).unwrap();
            let into_cell = game
                .legal_actions()
                .into_iter()
                .find(|action| matches!(action, Action::Move { to, .. } if *to == cell));
            game.apply(into_cell.unwrap()).unwrap();
            for fit in game.landings(cell, 0) {
                let under = game.is_covered(fit.zone);
                assert!(!(under && fit.now));
                shown += usize::from(under);
            }
        }
        assert!(shown > 0);
    }

    #[test]
    fn a_card_in_a_cell_can_go_to_an_empty_column() {
        let entry = registry::lookup_str("freecell").unwrap();
        let mut game = entry.start(1).unwrap();
        let cell = game.spec().first_of(ZoneRole::Cell).unwrap();
        let column = game.spec().first_of(ZoneRole::Tableau).unwrap();
        let card = game.state.zones[column.index()].pop().unwrap();
        game.state.zones[column.index()].clear();
        game.state.zones[cell.index()].push(card);
        assert!(game.landings(cell, 0).contains(&Fit {
            zone: column,
            index: 0,
            now: true,
        }));
    }

    #[test]
    fn a_pair_is_shown_even_while_it_is_covered() {
        let game = registry::lookup_str("pyramid-single-pass")
            .unwrap()
            .start(1)
            .unwrap();
        let mut covered = 0;
        for to in (0..game.spec().zones.len()).map(|zone| ZoneId(zone as u16)) {
            for fit in game.fitting(to) {
                let [a, b] = [to, fit.zone].map(|zone| game.zone(zone).last().unwrap().card);
                assert_eq!(a.rank.value() + b.rank.value(), 13);
                covered += usize::from(!fit.now);
            }
        }
        assert!(covered > 0);
    }

    #[test]
    fn a_row_is_shown_by_its_top_card_once_it_is_long_enough() {
        let (mut lone, mut whole) = (0, 0);
        for seed in 0..10 {
            let entry = registry::lookup_str("all-in-a-row-ii").unwrap();
            let mut game = entry.start(seed).unwrap();
            let home = game.spec().first_of(ZoneRole::Foundation).unwrap();
            let row = game.spec().first_of(ZoneRole::Reserve).unwrap();
            for _ in 0..40 {
                let len = game.zone(row).len();
                let expected = (len > 1).then(|| Fit {
                    zone: row,
                    index: len - 1,
                    now: true,
                });
                assert_eq!(game.fitting(home), Vec::from_iter(expected));
                if !game.zone(home).is_empty() {
                    lone += usize::from(len == 1);
                    whole += usize::from(len > 1);
                }
                let Some(&action) = game.legal_actions().last() else {
                    break;
                };
                game.apply(action).unwrap();
            }
        }
        assert!(lone > 0 && whole > 0, "{lone} {whole}");
    }

    #[test]
    fn cards_too_far_away_to_pair_are_not_shown() {
        for id in ["aces-square", "monte-carlo", "neighbour"] {
            let game = registry::lookup_str(id).unwrap().start(1).unwrap();
            for to in (0..game.spec().zones.len()).map(|zone| ZoneId(zone as u16)) {
                assert!(game.fitting(to).iter().all(|fit| fit.now), "{id}");
            }
        }
    }
}
