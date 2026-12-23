//! Patiences that remove pairs or groups of cards.

pub(crate) mod aces_square;
pub(crate) mod doublets;
pub(crate) mod elevens;
pub(crate) mod fifteens;
pub(crate) mod fourteen_out;
mod grid_builders;
pub(crate) mod monte_carlo;
pub(crate) mod neighbour;
pub(crate) mod nestor;
pub(crate) mod patient_pairs;
mod refill_pairs;
pub(crate) mod simple_carlo;
pub(crate) mod simple_pairs;
pub(crate) mod tens;
pub(crate) mod thirteens;
mod top_pairs;
pub(crate) mod triple_fourteens;
pub(crate) mod vertical;
