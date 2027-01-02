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

pub use cardkit::low::{Card, Rank, Suit};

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
