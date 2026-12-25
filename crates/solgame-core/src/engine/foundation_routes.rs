//! Compatibility paths for foundation-route games.

pub use crate::games::foundation_routes::aces_and_kings::{aces_and_kings, ACES_AND_KINGS};
pub use crate::games::foundation_routes::betsy_ross::{betsy_ross, BETSY_ROSS};
pub use crate::games::foundation_routes::calculation::{calculation, CALCULATION};
pub use crate::games::foundation_routes::interregnum::{interregnum, INTERREGNUM};
pub use crate::games::foundation_routes::odd_and_even::{odd_and_even, ODD_AND_EVEN};

#[cfg(test)]
mod tests {
    use crate::engine::{RankAdvance, RankStep, SuitRule};
    use crate::games::foundation_routes::link;
    use crate::{Card, Rank, Suit};

    #[test]
    fn arithmetic_steps_wrap_at_king_without_losing_suit_constraints() {
        let c = |rank, suit| Card { rank, suit };
        for (step, lower, upper) in [
            (RankAdvance::One, Rank::King, Rank::Ace),
            (RankAdvance::Two, Rank::Queen, Rank::Ace),
            (RankAdvance::Two, Rank::King, Rank::Two),
            (RankAdvance::Three, Rank::Queen, Rank::Two),
            (RankAdvance::Four, Rank::Queen, Rank::Three),
        ] {
            let rule = link(RankStep::Advance(step), SuitRule::Any);
            assert!(rule.holds(c(upper, Suit::Hearts), c(lower, Suit::Spades)));
            assert!(!rule.holds(c(lower, Suit::Hearts), c(upper, Suit::Spades)));
        }
        let suited = link(RankStep::Advance(RankAdvance::Two), SuitRule::Same);
        assert!(suited.holds(c(Rank::Two, Suit::Hearts), c(Rank::King, Suit::Hearts)));
        assert!(!suited.holds(c(Rank::Two, Suit::Hearts), c(Rank::King, Suit::Spades)));
    }
}
