//! The shape of the pyramid. See the rules profile in docs/pyramid-rules.md.

pub const ROWS: usize = 7;
pub const CELLS: usize = ROWS * (ROWS + 1) / 2;

/// An immutable pyramid location, indexed left-to-right from the apex.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position(usize);

impl Position {
    /// Stable row-major position within the 28-card layout.
    pub const fn from_index(index: usize) -> Option<Self> {
        if index < CELLS {
            Some(Self(index))
        } else {
            None
        }
    }

    pub const fn index(self) -> usize {
        self.0
    }

    pub fn new(row: usize, column: usize) -> Option<Self> {
        (row < ROWS && column <= row).then(|| Self(row * (row + 1) / 2 + column))
    }
}
