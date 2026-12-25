//! What rows of cards are worth as hands of poker or cribbage.

use crate::{Card, Rank};

/// How a hand earns points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandPoints {
    /// The usual points for poker hands, from 2 for a pair to 100 for a royal flush.
    Poker,
    /// One point for a poker hand that is a straight or better.
    PatHands,
    /// Fifteens, pairs, runs, flushes and his nobs, with a starter card.
    Cribbage,
}

/// The best poker hand in some cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PokerHand {
    Nothing,
    Pair,
    TwoPair,
    Three,
    Straight,
    Flush,
    FullHouse,
    Four,
    StraightFlush,
    RoyalFlush,
}

impl PokerHand {
    /// Up to five cards. A straight and a flush need all five.
    pub fn of(cards: &[Card]) -> Self {
        let mut counts = [0_u8; 13];
        for card in cards {
            counts[usize::from(card.rank.value()) - 1] += 1;
        }
        let whole = cards.len() == 5;
        let flush = whole && cards.iter().all(|card| card.suit == cards[0].suit);
        let single = whole && counts.iter().all(|&count| count <= 1);
        // The Ace lies below the Two or above the King.
        let high = single && counts[0] == 1 && counts[9..].iter().all(|&count| count == 1);
        let row = |cards: &[u8]| cards.iter().all(|&count| count == 1);
        let straight = high || single && counts.windows(5).any(row);
        counts.sort_unstable_by(|a, b| b.cmp(a));
        match (counts[0], counts[1]) {
            _ if flush && high => Self::RoyalFlush,
            _ if flush && straight => Self::StraightFlush,
            (4.., _) => Self::Four,
            (3, 2..) => Self::FullHouse,
            _ if flush => Self::Flush,
            _ if straight => Self::Straight,
            (3, _) => Self::Three,
            (2, 2) => Self::TwoPair,
            (2, _) => Self::Pair,
            _ => Self::Nothing,
        }
    }

    pub const fn points(self) -> u32 {
        match self {
            Self::Nothing => 0,
            Self::Pair => 2,
            Self::TwoPair => 5,
            Self::Three => 10,
            Self::Straight => 15,
            Self::Flush => 20,
            Self::FullHouse => 25,
            Self::Four => 50,
            Self::StraightFlush => 75,
            Self::RoyalFlush => 100,
        }
    }

    /// Whether the hand needs no more cards in draw poker.
    pub const fn is_pat(self) -> bool {
        self.points() >= Self::Straight.points()
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Nothing => "Nothing",
            Self::Pair => "Pair",
            Self::TwoPair => "Two pair",
            Self::Three => "Three",
            Self::Straight => "Straight",
            Self::Flush => "Flush",
            Self::FullHouse => "Full house",
            Self::Four => "Four",
            Self::StraightFlush => "Str. flush",
            Self::RoyalFlush => "Royal",
        }
    }
}

/// The points of a cribbage hand of up to four cards, with the starter once it is
/// turned up. Two for his heels belong to the whole game, not to a hand.
pub fn cribbage_points(hand: &[Card], starter: Option<Card>) -> u32 {
    let mut points = 0;
    if hand.len() == 4 && hand.iter().all(|card| card.suit == hand[0].suit) {
        points += 4 + u32::from(starter.is_some_and(|card| card.suit == hand[0].suit));
    }
    let nobs = |card: &&Card| {
        card.rank == Rank::Jack && starter.is_some_and(|starter| starter.suit == card.suit)
    };
    points += hand.iter().filter(nobs).count() as u32;

    let ranks: Vec<_> = hand
        .iter()
        .copied()
        .chain(starter)
        .map(|card| card.rank.value())
        .collect();
    // The longest run, and how many ways there are to make it.
    let (mut longest, mut ways) = (2, 0);
    for chosen in 1_u32..1 << ranks.len() {
        let mut picked: Vec<_> = ranks
            .iter()
            .enumerate()
            .filter(|(i, _)| chosen >> i & 1 == 1)
            .map(|(_, &rank)| rank)
            .collect();
        picked.sort_unstable();
        if picked.iter().map(|rank| rank.min(&10)).sum::<u8>() == 15 {
            points += 2;
        }
        if picked.len() == 2 && picked[0] == picked[1] {
            points += 2;
        }
        if picked.windows(2).all(|pair| pair[0] + 1 == pair[1]) {
            if picked.len() > longest {
                (longest, ways) = (picked.len(), 1);
            } else if picked.len() == longest {
                ways += 1;
            }
        }
    }
    if longest > 2 {
        points += longest as u32 * ways;
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Suit::{self, Clubs, Diamonds, Hearts, Spades};

    fn cards(hand: &[(u8, Suit)]) -> Vec<Card> {
        hand.iter()
            .map(|&(rank, suit)| Card {
                rank: Rank::ALL[usize::from(rank) - 1],
                suit,
            })
            .collect()
    }

    #[test]
    fn poker_hands_are_told_apart() {
        use PokerHand::*;
        let mixed = [Clubs, Hearts, Spades, Diamonds, Clubs];
        let of = |ranks: [u8; 5], suits: [Suit; 5]| {
            let hand: Vec<_> = ranks.into_iter().zip(suits).collect();
            PokerHand::of(&cards(&hand))
        };
        for (ranks, hand) in [
            ([1, 3, 5, 7, 9], Nothing),
            ([1, 3, 5, 9, 9], Pair),
            ([1, 3, 3, 9, 9], TwoPair),
            ([1, 9, 3, 9, 9], Three),
            ([3, 2, 1, 5, 4], Straight),
            ([13, 10, 1, 12, 11], Straight),
            ([12, 13, 1, 2, 3], Nothing),
            ([3, 9, 3, 9, 9], FullHouse),
            ([9, 9, 3, 9, 9], Four),
        ] {
            assert_eq!(of(ranks, mixed), hand, "{ranks:?}");
        }
        assert_eq!(of([1, 3, 5, 7, 9], [Hearts; 5]), Flush);
        assert_eq!(of([5, 6, 7, 8, 9], [Hearts; 5]), StraightFlush);
        assert_eq!(of([1, 2, 3, 4, 5], [Hearts; 5]), StraightFlush);
        assert_eq!(of([10, 1, 11, 13, 12], [Hearts; 5]), RoyalFlush);
        let short = |hand: &[(u8, Suit)]| PokerHand::of(&cards(hand));
        assert_eq!(short(&[(5, Clubs), (5, Hearts)]), Pair);
        assert_eq!(
            short(&[(5, Clubs), (6, Clubs), (7, Clubs), (8, Clubs)]),
            Nothing
        );
        assert_eq!(short(&[]), Nothing);
    }

    /// Well-known hands with well-known values.
    #[test]
    fn cribbage_hands_add_up() {
        let best = cards(&[(5, Clubs), (5, Hearts), (5, Spades), (11, Diamonds)]);
        let five = cards(&[(5, Diamonds)])[0];
        assert_eq!(cribbage_points(&best, Some(five)), 29);
        assert_eq!(cribbage_points(&best, None), 6 + 6 + 2);
        // Two runs of three, a pair and two fifteens.
        let double = cards(&[(7, Clubs), (8, Hearts), (8, Spades), (9, Diamonds)]);
        assert_eq!(cribbage_points(&double, None), 6 + 2 + 4);
        // A run of five counts once.
        let run = cards(&[(1, Clubs), (2, Hearts), (3, Spades), (4, Diamonds)]);
        assert_eq!(cribbage_points(&run, Some(five)), 5 + 2);
        // A flush of four, of five, and a starter that does not help it.
        let flush = cards(&[(2, Clubs), (4, Clubs), (6, Clubs), (12, Clubs)]);
        let starter = |suit| Some(cards(&[(8, suit)])[0]);
        assert_eq!(cribbage_points(&flush, None), 4);
        assert_eq!(cribbage_points(&flush, starter(Clubs)), 5);
        assert_eq!(cribbage_points(&flush, starter(Hearts)), 4);
        assert_eq!(cribbage_points(&flush[1..], None), 0);
        assert_eq!(cribbage_points(&[], None), 0);
    }
}
