//! Cards, seeded shuffles and the rules engine every game runs on.
//!
//! A seed and the accepted actions rebuild a deal exactly, so a shuffle or a
//! rule must not change without its revision changing.

// An error must not end a game: handle it, or write the code so that there is none.
#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

pub mod engine;
pub mod freecell;
// The recipes are fixed, and the tests start every game. A mistake in one stops there.
#[allow(clippy::expect_used, clippy::unreachable, clippy::unwrap_used)]
mod games;
pub mod golf;
pub mod pyramid;
pub mod scoring;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

impl Suit {
    pub const ALL: [Self; 4] = [Self::Clubs, Self::Diamonds, Self::Hearts, Self::Spades];
    pub fn is_red(self) -> bool {
        matches!(self, Self::Diamonds | Self::Hearts)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Rank {
    Ace = 1,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    /// Not in [`Rank::ALL`], and far enough from the other ranks to be no
    /// neighbour of theirs. Its suit only tells the red one from the black one.
    Joker = 100,
}

impl Rank {
    pub const ALL: [Self; 13] = [
        Self::Ace,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Five,
        Self::Six,
        Self::Seven,
        Self::Eight,
        Self::Nine,
        Self::Ten,
        Self::Jack,
        Self::Queen,
        Self::King,
    ];
    pub const fn value(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

impl Card {
    pub fn is_joker(self) -> bool {
        self.rank == Rank::Joker
    }
}

/// Stock rules for Klondike. Both profiles allow unlimited waste recycling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawProfile {
    #[default]
    One,
    Three,
}

impl DrawProfile {
    const fn count(self) -> usize {
        match self {
            Self::One => 1,
            Self::Three => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KlondikeLayout {
    Classic,
    Thoughtful,
    Whitehead,
    Easthaven,
    Yukon,
    Russian,
}

impl KlondikeLayout {
    pub const fn has_stock(self) -> bool {
        !self.is_yukon_family()
    }

    pub(crate) const fn is_yukon_family(self) -> bool {
        matches!(self, Self::Yukon | Self::Russian)
    }

    pub(crate) const fn is_easthaven(self) -> bool {
        matches!(self, Self::Easthaven)
    }

    pub(crate) const fn is_whitehead(self) -> bool {
        matches!(self, Self::Whitehead)
    }
}

#[derive(Debug, Clone)]
struct History<T> {
    past: Vec<T>,
    future: Vec<T>,
}

// Saves reproduce the played line. Unplayed redo choices are session-local.
impl<T: PartialEq> PartialEq for History<T> {
    fn eq(&self, other: &Self) -> bool {
        self.past == other.past
    }
}
impl<T: Eq> Eq for History<T> {}
impl<T> History<T> {
    fn new() -> Self {
        Self {
            past: vec![],
            future: vec![],
        }
    }
    fn push(&mut self, before: T) {
        self.future.clear();
        self.past.push(before);
    }
    fn undo(&mut self, current: &mut T) -> bool {
        let Some(previous) = self.past.pop() else {
            return false;
        };
        self.future.push(std::mem::replace(current, previous));
        true
    }
    fn redo(&mut self, current: &mut T) -> bool {
        let Some(next) = self.future.pop() else {
            return false;
        };
        self.past.push(std::mem::replace(current, next));
        true
    }
}

/// SplitMix64 for deterministic deals (not for security applications).
pub(crate) struct DealRng(pub(crate) u64);
impl DealRng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }
    pub(crate) fn below(&mut self, n: u64) -> usize {
        let threshold = n.wrapping_neg() % n;
        loop {
            let v = self.next();
            if v >= threshold {
                return (v % n) as usize;
            }
        }
    }
}
