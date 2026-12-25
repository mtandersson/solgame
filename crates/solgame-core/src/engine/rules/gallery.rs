//! Rows of piles that each start with a rank of their own ([`Gallery`]).

use super::super::spec::{EmptyAccepts, Gallery, Trades};
use super::{RuleGame, ZoneId, ZoneRole};
use crate::Rank;

impl RuleGame {
    /// The rank that a pile of the gallery starts with once it is right.
    fn right_start(&self, zone: ZoneId) -> Option<Rank> {
        self.spec.gallery()?;
        let zone = &self.spec.zones[zone.index()];
        match zone.empty_override {
            Some(EmptyAccepts::Rank(rank)) if zone.role == ZoneRole::Tableau => Some(rank),
            _ => None,
        }
    }

    /// Whether a pile of the gallery starts right, so that its cards stay there.
    pub fn is_settled(&self, zone: ZoneId) -> bool {
        self.right_start(zone).is_some_and(|rank| {
            let first = self.zone(zone).first();
            first.is_some_and(|first| first.card.rank == rank)
        })
    }

    pub(super) fn may_be_built_on(&self, zone: ZoneId) -> bool {
        match self.spec.gallery() {
            Some(Gallery {
                builds_anywhere: false,
                ..
            }) => {
                self.right_start(zone).is_none()
                    || self.zone(zone).is_empty()
                    || self.is_settled(zone)
            }
            _ => true,
        }
    }

    /// Whether two piles of the gallery may change places.
    pub(super) fn trades(&self, a: ZoneId, b: ZoneId) -> bool {
        let Some(gallery) = self.spec.gallery() else {
            return false;
        };
        let first = |zone: ZoneId| self.zone(zone).first().map(|first| first.card.rank);
        let (Some(from_a), Some(from_b)) = (first(a), first(b)) else {
            return false;
        };
        let (Some(at_a), Some(at_b)) = (self.right_start(a), self.right_start(b)) else {
            return false;
        };
        if self.is_settled(a) || self.is_settled(b) {
            return false;
        }
        let right = [at_b == from_a, at_a == from_b];
        match gallery.trades {
            Trades::Never => false,
            Trades::BothRight => right == [true; 2],
            Trades::OneRight => right.contains(&true),
        }
    }

    /// Whether this legal move also sends the cards of `to` back to `from`.
    pub(crate) fn changes_places(&self, from: ZoneId, count: u8, to: ZoneId) -> bool {
        if self.swaps(from, to) {
            return true;
        }
        let first = self.zone(from).first().map(|first| first.card);
        let rule = self.rule_for(ZoneRole::Tableau, ZoneRole::Tableau);
        let (Some(first), Some(rule)) = (first, rule) else {
            return false;
        };
        let count = usize::from(count);
        count == self.zone(from).len()
            && self.trades(from, to)
            && self.check_landing(from, first, count, to, rule).is_err()
    }
}
