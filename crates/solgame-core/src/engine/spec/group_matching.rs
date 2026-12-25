//! Which cards a removal group accepts, and which partial groups can still grow.

use super::{GroupRule, SpecialGroup};
use crate::{Card, Rank};

impl GroupRule {
    fn suits_fit(&self, cards: &[Card]) -> bool {
        !self.one_suit || cards.iter().all(|card| card.suit == cards[0].suit)
    }

    /// How many number cards there are, their sum and the number of other cards,
    /// unless these cards can never be part of a group that adds up.
    fn numeric(&self, cards: &[Card]) -> Option<(usize, u16, usize)> {
        let numbers: Vec<_> = cards
            .iter()
            .map(|card| card.rank)
            .filter(|rank| rank.value() <= self.highest_numeric.value())
            .collect();
        let others = cards.len() - numbers.len();
        let repeats = (1..numbers.len()).any(|i| numbers[..i].contains(&numbers[i]));
        let fits = others <= usize::from(self.with_court) && !(self.with_court && repeats);
        fits.then(|| {
            let sum = numbers.iter().map(|rank| u16::from(rank.value())).sum();
            (numbers.len(), sum, others)
        })
    }

    fn special_prefix(&self, cards: &[Card]) -> bool {
        let ranks: Vec<Rank> = cards.iter().map(|card| card.rank).collect();
        ranks.len() <= self.special_len()
            && match self.special {
                SpecialGroup::Never => false,
                SpecialGroup::OneOfEach(expected) => ranks
                    .iter()
                    .enumerate()
                    .all(|(i, rank)| expected.contains(rank) && !ranks[..i].contains(rank)),
                SpecialGroup::SameRankFour(min) => ranks.first().is_none_or(|first| {
                    first.value() >= min.value() && ranks.iter().all(|rank| rank == first)
                }),
            }
    }

    fn special_len(&self) -> usize {
        match self.special {
            SpecialGroup::Never => 0,
            SpecialGroup::OneOfEach(ranks) => ranks.len(),
            SpecialGroup::SameRankFour(_) => 4,
        }
    }

    pub(crate) fn accepts(&self, cards: &[Card]) -> bool {
        let sizes = usize::from(self.numeric_min)..=usize::from(self.numeric_max);
        self.suits_fit(cards)
            && (self.numeric(cards).is_some_and(|(count, sum, others)| {
                sizes.contains(&count)
                    && sum == u16::from(self.total)
                    && others == usize::from(self.with_court)
            }) || (cards.len() == self.special_len() && self.special_prefix(cards)))
    }

    pub(crate) fn can_extend(&self, cards: &[Card]) -> bool {
        self.suits_fit(cards)
            && (self.numeric(cards).is_some_and(|(count, sum, others)| {
                let more_numbers =
                    count < usize::from(self.numeric_max) && sum < u16::from(self.total);
                let needs_court = others < usize::from(self.with_court)
                    && count <= usize::from(self.numeric_max)
                    && sum <= u16::from(self.total);
                more_numbers || needs_court
            }) || (cards.len() < self.special_len() && self.special_prefix(cards)))
    }
}
