//! FreeCell as data. Equivalent to the legacy [`crate::freecell`] engine, except
//! that the pointless cell-to-cell move is not offered.

// Compatibility paths for the public game declarations.
pub use crate::games::freecell::bakers::{bakers, BAKERS};
pub use crate::games::freecell::classic::{freecell, FREECELL};
pub use crate::games::freecell::eight_off::{eight_off, EIGHT_OFF};
pub use crate::games::freecell::forecell::{forecell, FORECELL};
pub use crate::games::freecell::king_cell::{king_cell, KING_CELL};
pub use crate::games::freecell::seahaven::{seahaven, SEAHAVEN};
pub use crate::games::freecell::seven_by_five::{seven_by_five, SEVEN_BY_FIVE};
pub use crate::games::freecell::seven_by_four::{seven_by_four, SEVEN_BY_FOUR};
