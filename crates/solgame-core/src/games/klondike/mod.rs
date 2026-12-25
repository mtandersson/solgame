//! Klondike-family declarations, including selectable draw profiles.

use std::sync::Arc;

use crate::engine::{GameId, GameSpec, Redeals};
use crate::KlondikeLayout;

pub(crate) mod agnes_two;
pub(crate) mod arabella;
pub(crate) mod bad_seven;
pub(crate) mod barrier;
pub(crate) mod big_deal;
pub(crate) mod boost;
mod builders;
pub(crate) mod can_can;
pub(crate) mod cascade;
pub(crate) mod chinese_klondike;
pub(crate) mod choice;
pub(crate) mod club;
pub(crate) mod darwin;
pub(crate) mod doorway;
pub(crate) mod double_gold_mine;
pub(crate) mod double_gold_rush;
pub(crate) mod double_jane;
pub(crate) mod double_kingsley;
pub(crate) mod dumfries;
pub(crate) mod eight_by_eight;
pub(crate) mod galloway;
pub(crate) mod great_triangle;
pub(crate) mod half_klondike;
pub(crate) mod jane;
pub(crate) mod joker_klondike;
pub(crate) mod open_gargantua;
pub(crate) mod quizzie;
pub(crate) mod single_left;
pub(in crate::games) mod table;
pub(crate) mod taking_silk;
pub(crate) mod thirty;
mod variant_builders;
pub(crate) use builders::{build, ANY_COLOUR_SUIT};
pub(crate) mod agnes_bernauer;
pub(crate) mod agnes_sorel;
pub(crate) mod alaska;
pub(crate) mod athena;
pub(crate) mod aunt_mary;
pub(crate) mod batsford;
pub(crate) mod batsford_again;
pub(crate) mod big_harp;
pub(crate) mod blind_alleys;
pub(crate) mod brazilian;
pub(crate) mod brigade;
pub(crate) mod bureau;
pub(crate) mod carlton;
pub(crate) mod double_easthaven;
pub(crate) mod double_klondike;
pub(crate) mod double_trigon;
pub(crate) mod draw_one;
pub(crate) mod draw_three;
pub(crate) mod eastcliff;
pub(crate) mod easthaven;
pub(crate) mod endless_harp;
pub(crate) mod eternal_triangle;
pub(crate) mod gold_mine;
pub(crate) mod harp;
pub(crate) mod haystack;
pub(crate) mod inquisitor;
pub(crate) mod irmgard;
pub(crate) mod king_albert;
pub(crate) mod kingsdown_eights;
pub(crate) mod kingsley;
pub(crate) mod lady_jane;
pub(crate) mod lanes;
pub(crate) mod legion;
pub(crate) mod morehead;
pub(crate) mod motley;
pub(crate) mod moving_left;
pub(crate) mod needle;
pub(crate) mod nine_across;
pub(crate) mod pantagruel;
pub(crate) mod pas_seul;
pub(crate) mod pitchfork;
pub(crate) mod quadruple_klondike;
pub(crate) mod quadruple_trigon;
pub(crate) mod raglan;
pub(crate) mod right_triangle;
pub(crate) mod robin;
pub(crate) mod russian;
pub(crate) mod sally;
pub(crate) mod scarp;
pub(crate) mod senate;
pub(crate) mod seven_devils;
pub(crate) mod six_by_six;
pub(crate) mod small_triangle;
pub(crate) mod smokey;
pub(crate) mod somerset;
pub(crate) mod souter;
pub(crate) mod spike;
pub(crate) mod steps;
pub(crate) mod steve;
pub(crate) mod stonewall;
pub(crate) mod strata;
pub(crate) mod suit_triangle;
pub(crate) mod swiss;
pub(crate) mod thirty_six;
pub(crate) mod thoughtful;
pub(crate) mod three_bears;
pub(crate) mod thumb_and_pouch;
pub(crate) mod trigon;
pub(crate) mod trigon_left;
pub(crate) mod triple_easthaven;
pub(crate) mod triple_klondike;
pub(crate) mod triple_left;
pub(crate) mod triple_triangle;
pub(crate) mod tripleharp;
pub(crate) mod usk;
pub(crate) mod westhaven;
pub(crate) mod whitehead;
pub(crate) mod whitehorse;
pub(crate) mod wildcards;
pub(crate) mod willow;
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
pub(crate) mod big_bertha;
pub(crate) mod gold_rush;
pub(crate) mod muse;
pub(crate) mod queen_victoria;
pub(crate) mod trevi_garden;
