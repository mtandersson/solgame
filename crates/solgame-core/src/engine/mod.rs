//! Generic, spec-driven engine. See `docs/architecture.md`.
//!
//! `model` holds the shared `Action`/`Event`/`View` types and the `Game` trait,
//! `spec` the declarative rule vocabulary, `rules` the one interpreter, and
//! per-game modules (`klondike`) the specs themselves.

pub mod accordion;
pub mod aces_up;
pub mod assist;
pub mod australian_patience;
pub mod bakers_dozen;
pub mod batsford;
pub mod black_hole;
pub mod bristol;
pub mod canfield;
pub mod cell_games;
pub mod clock;
pub mod corner_suite;
pub mod dead_end;
pub mod demo;
pub mod double_klondike;
pub mod fan;
pub mod five_piles;
pub mod flower_garden;
pub mod forty_thieves;
pub mod foundation_routes;
pub mod fourteen_out;
pub mod freecell;
pub mod gaps;
pub mod golf;
pub mod hands;
pub mod house_rules;
pub mod klondike;
pub mod links;
mod model;
pub mod monte_carlo;
pub mod nestor;
pub mod pairing_grid;
pub mod pyramid;
pub mod registry;
pub mod robert;
mod rule_text;
mod rules;
pub mod save;
pub mod scorpion;
pub mod simple_simon;
pub mod sir_tommy;
mod spec;
pub mod spider;
pub mod streets_and_alleys;
pub mod supply;
pub mod thirteens;
pub mod tripeaks;
pub mod trusty_twelve;
pub mod yukon;

pub use model::*;
pub use rules::{Fit, Hand, RuleGame};
pub use spec::*;
