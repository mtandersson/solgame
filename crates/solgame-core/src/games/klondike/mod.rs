//! Klondike-family declarations, including selectable draw profiles.

use std::sync::Arc;

use crate::engine::{GameId, GameSpec, Redeals};
use crate::KlondikeLayout;

mod builders;
pub(crate) use builders::{build, single_pass, tableau_rules, validated, ANY_COLOUR_SUIT};
pub(crate) mod alaska;
pub(crate) mod aunt_mary;
pub(crate) mod big_harp;
pub(crate) mod blind_alleys;
pub(crate) mod draw_one;
pub(crate) mod draw_three;
pub(crate) mod eastcliff;
pub(crate) mod easthaven;
pub(crate) mod russian;
pub(crate) mod thoughtful;
pub(crate) mod thumb_and_pouch;
pub(crate) mod whitehead;
pub(crate) mod yukon;

/// Klondike with `draw` cards turned per stock click (1 or 3) and unlimited redeals.
pub fn klondike(draw: u8) -> Arc<GameSpec> {
    let identity = if draw == 3 {
        draw_three::IDENTITY
    } else {
        draw_one::IDENTITY
    };
    build(
        GameId::new(identity.key),
        identity.title,
        draw,
        Redeals::Unlimited,
        KlondikeLayout::Classic,
    )
}
