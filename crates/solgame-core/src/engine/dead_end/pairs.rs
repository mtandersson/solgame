//! Whether the cards that must go can still be paired off, in games that only
//! remove pairs. Every card needs a partner of its own, and neither of the two may
//! have to wait for the other.

use super::super::rules::Seen;
use super::super::{PairMatch, RuleGame, SingleRemoval, ZoneRole};
use super::reach::{Reach, Tables};
use crate::Rank;

/// Cards that depend on each other; larger groups are left to the search.
const MOST_IN_GROUP: usize = 20;

/// The proof, worked out one card at a time.
pub(super) struct Pairs {
    game: RuleGame,
    seen: Seen,
    /// The cards that need a partner, by their place in [`Reach`].
    cards: Vec<usize>,
    /// For each card done so far, those that can be open while it is still there.
    open: Vec<Vec<bool>>,
}

impl Pairs {
    /// `None` for games that this proof does not suit.
    pub(super) fn new(game: &RuleGame, seen: &Seen, tables: &Tables) -> Option<Self> {
        let spec = game.spec();
        // Nothing else may move a card that waits for its partner.
        let only_pairs = spec.rules.is_empty()
            && spec
                .refill
                .is_none_or(|rule| rule.from == ZoneRole::Stock && rule.fallback.is_none());
        let rule = spec.pair.as_ref().filter(|_| only_pairs)?;
        if matches!(
            rule.matching,
            PairMatch::Never | PairMatch::Group(_) | PairMatch::Stretch(_)
        ) || matches!(
            rule.single,
            SingleRemoval::Dominated { .. } | SingleRemoval::Enclosed
        ) {
            return None;
        }
        let free = Reach::of(game, seen, tables, None)?;
        let needs_partner = |&i: &usize| {
            let alone = |rank: Rank| match rule.single {
                SingleRemoval::Rank(single) => single == rank,
                SingleRemoval::From(first) => rank.value() >= first.value(),
                _ => false,
            };
            !free.is_gone(i) && free.card(i).is_some_and(|card| !alone(card.rank))
        };
        Some(Self {
            cards: (0..free.len()).filter(needs_partner).collect(),
            open: Vec::new(),
            game: game.proof_position(),
            seen: seen.clone(),
        })
    }

    /// Look at one more card. `Some(false)` only if the deal is certainly lost.
    pub(super) fn step(&mut self, tables: &Tables) -> Option<bool> {
        if let Some(&held) = self.cards.get(self.open.len()) {
            let Some(without) = Reach::of(&self.game, &self.seen, tables, Some(held)) else {
                return Some(true);
            };
            let at_hand = self.cards.iter().map(|&other| without.is_at_hand(other));
            self.open.push(at_hand.collect());
            return None;
        }
        Some(self.may_win(tables))
    }

    fn may_win(&self, tables: &Tables) -> bool {
        let Some(free) = Reach::of(&self.game, &self.seen, tables, None) else {
            return true;
        };
        let (cards, open) = (&self.cards, &self.open);
        let Some(rule) = &self.game.spec().pair else {
            return true;
        };
        let pairs = |a: usize, b: usize| {
            let both = free.card(cards[a]).zip(free.card(cards[b]));
            a != b
                && open[a][b]
                && open[b][a]
                && both.is_some_and(|(one, other)| rule.matching.holds(one, other))
        };
        let partners: Vec<Vec<usize>> = (0..cards.len())
            .map(|a| (0..cards.len()).filter(|&b| pairs(a, b)).collect())
            .collect();

        let mut grouped = vec![false; cards.len()];
        for start in 0..cards.len() {
            if grouped[start] {
                continue;
            }
            grouped[start] = true;
            let mut group = vec![start];
            let mut next = 0;
            while next < group.len() {
                for &other in &partners[group[next]] {
                    if !std::mem::replace(&mut grouped[other], true) {
                        group.push(other);
                    }
                }
                next += 1;
            }
            if group.len() > MOST_IN_GROUP {
                continue;
            }
            let bit = |a: usize| {
                group
                    .iter()
                    .position(|&b| b == a)
                    .map_or(0, |place| 1u32 << place)
            };
            let links: Vec<u32> = group
                .iter()
                .map(|&a| partners[a].iter().map(|&b| bit(b)).sum())
                .collect();
            let needed = group
                .iter()
                .filter(|&&a| free.must_leave(cards[a]))
                .map(|&a| bit(a))
                .sum();
            let mut failed = std::collections::HashSet::new();
            if !can_pair(needed, (1u32 << group.len()) - 1, &links, &mut failed) {
                return false;
            }
        }
        true
    }
}

/// Whether every card in `needed` gets a partner of its own from those in `left`.
fn can_pair(
    needed: u32,
    left: u32,
    links: &[u32],
    failed: &mut std::collections::HashSet<u32>,
) -> bool {
    if needed == 0 {
        return true;
    }
    if failed.contains(&left) {
        return false;
    }
    let first = needed.trailing_zeros() as usize;
    let mut choices = links[first] & left;
    while choices != 0 {
        let partner = choices.isolate_lowest_one();
        let gone = partner | 1 << first;
        if can_pair(needed & !gone, left & !gone, links, failed) {
            return true;
        }
        choices &= !partner;
    }
    failed.insert(left);
    false
}
