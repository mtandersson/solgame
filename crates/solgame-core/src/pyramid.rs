//! The shape of the pyramid. See the rules profile in docs/pyramid-rules.md.

pub const ROWS: usize = 7;
pub const CELLS: usize = ROWS * (ROWS + 1) / 2;

/// An immutable pyramid location, indexed left-to-right from the apex.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position(usize);

impl Position {
    pub fn new(row: usize, column: usize) -> Option<Self> {
        (row < ROWS && column <= row).then(|| Self(row * (row + 1) / 2 + column))
    }
}
