//! Memory games: hidden cards are turned up one at a time to find pairs.

use super::super::{Action, CardState, Event, Events, IllegalMove, RuleGame, ZoneId};
use crate::Card;

impl RuleGame {
    fn memory_cards(&self) -> impl Iterator<Item = (ZoneId, &CardState)> {
        let from = self.spec.pair.iter().flat_map(|rule| &rule.from);
        from.flat_map(|&role| self.spec.zones_of(role))
            .filter_map(|zone| Some((zone, self.zone(zone).last()?)))
    }

    /// The cards that lie open now: none, one, or two that did not match.
    pub fn turned_up(&self) -> Vec<(ZoneId, Card)> {
        self.memory_cards()
            .filter(|(_, state)| state.face_up)
            .map(|(zone, state)| (zone, state.card))
            .collect()
    }

    /// Whether these two make a pair in this game, wherever they lie.
    pub fn is_pair(&self, a: Card, b: Card) -> bool {
        let rule = self.spec.pair.as_ref();
        rule.is_some_and(|rule| rule.matching.holds(a, b))
    }

    pub(in crate::engine::rules) fn turns(&self) -> Vec<Action> {
        self.memory_cards()
            .filter(|(_, state)| !state.face_up)
            .map(|(zone, _)| Action::TurnUp(zone))
            .collect()
    }

    pub(in crate::engine::rules) fn check_turn_up(&self, zone: ZoneId) -> Result<(), IllegalMove> {
        if !self.spec.is_memory() {
            return Err(IllegalMove::NoRule);
        }
        let role = self.role(zone).ok_or(IllegalMove::UnknownZone)?;
        let rule = self.spec.pair.as_ref().ok_or(IllegalMove::NoRule)?;
        if !rule.from.contains(&role) {
            return Err(IllegalMove::NoRule);
        }
        let card = self.zone(zone).last().ok_or(IllegalMove::Empty)?;
        if card.face_up {
            return Err(IllegalMove::NotPlayable);
        }
        Ok(())
    }

    /// Turn up a checked card and take the pair away if there is one.
    pub(in crate::engine::rules) fn turn_up(&mut self, zone: ZoneId, events: &mut Events) {
        let mut open = self.turned_up();
        if open.len() > 1 {
            for (zone, _) in open.drain(..) {
                self.turn_over(zone, false, events);
            }
        }
        self.turn_over(zone, true, events);
        let card = self.zone(zone)[0].card;
        let Some(&(first, _)) = open.iter().find(|&&(_, other)| self.is_pair(card, other)) else {
            return;
        };
        let rule = self.spec.pair.as_ref().expect("checked");
        let to = self.spec.first_of(rule.to).expect("validated");
        for from in [first, zone] {
            let card = self.state.zones[from.index()].pop().expect("open card");
            self.state.zones[to.index()].push(card);
            events.push(Event::CardsMoved { from, to, count: 1 });
        }
    }

    fn turn_over(&mut self, zone: ZoneId, face_up: bool, events: &mut Events) {
        self.state.zones[zone.index()][0].face_up = face_up;
        events.push(Event::CardFlipped {
            zone,
            index: 0,
            face_up,
        });
    }
}
