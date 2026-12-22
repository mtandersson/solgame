//! Which ranks a removal group accepts, and which partial groups can still grow.

use super::{GroupRule, SpecialGroup};
use crate::Rank;

impl GroupRule {
    fn numeric_sum(&self, ranks: &[Rank]) -> Option<u16> {
        ranks
            .iter()
            .all(|rank| rank.value() <= self.highest_numeric.value())
            .then(|| ranks.iter().map(|rank| u16::from(rank.value())).sum())
    }

    fn special_prefix(&self, ranks: &[Rank]) -> bool {
        match self.special {
            SpecialGroup::DistinctThree(expected) => {
                ranks.len() <= expected.len()
                    && ranks
                        .iter()
                        .enumerate()
                        .all(|(i, rank)| expected.contains(rank) && !ranks[..i].contains(rank))
            }
            SpecialGroup::SameRankFour(min) => {
                ranks.len() <= 4
                    && ranks.first().is_none_or(|first| {
                        first.value() >= min.value() && ranks.iter().all(|rank| rank == first)
                    })
            }
        }
    }

    fn special_len(&self) -> usize {
        match self.special {
            SpecialGroup::DistinctThree(_) => 3,
            SpecialGroup::SameRankFour(_) => 4,
        }
    }

    pub(crate) fn accepts(&self, ranks: &[Rank]) -> bool {
        ((usize::from(self.numeric_min)..=usize::from(self.numeric_max)).contains(&ranks.len())
            && self.numeric_sum(ranks) == Some(u16::from(self.total)))
            || (ranks.len() == self.special_len() && self.special_prefix(ranks))
    }

    pub(crate) fn can_extend(&self, ranks: &[Rank]) -> bool {
        (ranks.len() < usize::from(self.numeric_max)
            && self
                .numeric_sum(ranks)
                .is_some_and(|sum| sum < u16::from(self.total)))
            || (ranks.len() < self.special_len() && self.special_prefix(ranks))
    }
}
