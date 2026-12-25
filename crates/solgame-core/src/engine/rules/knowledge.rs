//! What the player can know about the cards of a deal, and a board that agrees with it.

use super::super::spec::Layout;
use super::{RuleGame, Snapshot, ZoneId, ZoneRole};
use crate::Card;

/// For every card of the deal, by instance, whether the player has seen it.
pub(in crate::engine) type Seen = Vec<bool>;

impl RuleGame {
    /// The cards that lie open now or did so at any earlier point of this deal,
    /// also in moves that were taken back. A shuffle makes the player lose track of
    /// the cards, so only what was open since the last one counts.
    pub(in crate::engine) fn seen_cards(&self) -> Seen {
        let count = self.state.zones.iter().map(Vec::len).sum();
        let mut seen = vec![false; count];
        let earlier = self.history.past.iter().chain(&self.history.future);
        let shuffles = self.spec.redeals_shuffle();
        let tracked =
            earlier.filter(|state| !shuffles || state.redeals_used == self.state.redeals_used);
        for state in tracked.chain([&self.state]) {
            self.note_visible(state, &mut seen);
        }
        seen
    }

    /// Add the cards on show now to those in `seen`, and return the new ones.
    pub(in crate::engine) fn newly_seen(&self, seen: &Seen) -> Vec<usize> {
        let mut now = seen.clone();
        self.note_visible(&self.state, &mut now);
        (0..now.len()).filter(|&i| now[i] && !seen[i]).collect()
    }

    fn note_visible(&self, state: &Snapshot, seen: &mut Seen) {
        let first_waste = self.spec.first_of(ZoneRole::Waste);
        for (index, (zone, cards)) in self.spec.zones.iter().zip(&state.zones).enumerate() {
            // In a pile only the top card shows, or all cards of the last draw.
            let shown = match (zone.role, zone.layout) {
                (ZoneRole::Foundation | ZoneRole::Discard, _) => cards.len(),
                (ZoneRole::Stock, _) => 1,
                (_, Layout::Pile) if first_waste == Some(ZoneId(index as u16)) => {
                    state.waste_batches.last().map_or(1, |&n| n.max(1)).into()
                }
                (_, Layout::Pile) => 1,
                _ => cards.len(),
            };
            for card in cards.iter().rev().take(shown).filter(|card| card.face_up) {
                seen[card.instance.0] = true;
            }
        }
    }

    /// Let two cards trade places, leaving the piles as they are. For a search that
    /// tries what an unseen card may turn out to be.
    pub(in crate::engine) fn trade_places(&mut self, one: usize, other: usize) {
        let card_of = |game: &Self, instance: usize| -> Card {
            let mut cards = game.state.zones.iter().flatten();
            cards
                .find(|card| card.instance.0 == instance)
                .expect("a card of this deal")
                .card
        };
        let (first, second) = (card_of(self, one), card_of(self, other));
        for card in self.state.zones.iter_mut().flatten() {
            if card.instance.0 == one {
                card.card = second;
            } else if card.instance.0 == other {
                card.card = first;
            }
        }
    }
}
