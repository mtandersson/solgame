//! Spider-family declarations and parameterized suit profiles.

use std::sync::Arc;

use self::builders::build;
use crate::engine::spider::{SpiderProfile, SpideretteSuits, SPIDER_4SUIT_SHUFFLE_REVISION};
use crate::engine::GameSpec;
use crate::Suit;

pub(crate) mod applegate;
pub(crate) mod beetle;
pub(crate) mod big_divorce;
pub(crate) mod big_spider;
pub(crate) mod big_york;
pub(crate) mod black_widow;
pub(crate) mod brown_recluse;
pub(crate) mod brush;
mod builders;
pub(crate) mod chelicera;
pub(crate) mod chinese_spider;
pub(crate) mod double_russian_spider;
pub(crate) mod double_scorpion;
pub(crate) mod fair_maids;
pub(crate) mod farmers_wife;
pub(crate) mod fechters_game;
pub(crate) mod four_suit;
pub(crate) mod freds_spider;
pub(crate) mod freds_spider_three_deck;
pub(crate) mod grandmothers_game;
pub(crate) mod grounds_for_a_divorce;
pub(crate) mod how_they_run;
pub(crate) mod huge_spider;
pub(crate) mod incompatibility;
pub(crate) mod inverted_four_suits;
pub(crate) mod inverted_one_suit;
pub(crate) mod inverted_two_suits;
pub(crate) mod joker_scorpion;
pub(crate) mod lily;
pub(crate) mod mrs_mop;
pub(crate) mod one_suit;
pub(crate) mod relaxed_spider;
pub(crate) mod scorpion;
pub(crate) mod scorpion_head;
pub(crate) mod scorpion_tail;
pub(crate) mod short_tail;
pub(crate) mod simon_jester;
pub(crate) mod simple_simon;
pub(crate) mod spider_3x3;
pub(crate) mod spider_four_deck;
pub(crate) mod spider_three_deck;
pub(crate) mod spiderette;
pub(crate) mod spidike;
pub(in crate::games) mod table;
pub(crate) mod tarantula;
pub(crate) mod three_blind_mice;
pub(crate) mod trillium;
pub(crate) mod triple_scorpion;
pub(crate) mod two_suit;
pub(crate) mod very_big_divorce;
pub(crate) mod wake_robin;
pub(crate) mod wake_robin_three_deck;
pub(crate) mod wasp;
pub(crate) mod will_o_the_wisp;
pub(crate) mod york;

/// Compatibility factory for the two original generic profiles.
pub fn spider(two_suit: bool) -> Arc<GameSpec> {
    spider_with_profile(if two_suit {
        SpiderProfile::TwoSuit
    } else {
        SpiderProfile::OneSuit
    })
}

pub fn spider_with_profile(profile: SpiderProfile) -> Arc<GameSpec> {
    let (id, title, run_suits) = match profile {
        SpiderProfile::OneSuit => (
            one_suit::IDENTITY.key,
            one_suit::IDENTITY.title,
            Some(vec![Suit::Spades; 8]),
        ),
        SpiderProfile::TwoSuit => (
            two_suit::IDENTITY.key,
            two_suit::IDENTITY.title,
            Some([[Suit::Hearts; 4], [Suit::Spades; 4]].concat()),
        ),
        SpiderProfile::FourSuit => (four_suit::IDENTITY.key, four_suit::IDENTITY.title, None),
        SpiderProfile::Spiderette => return spiderette::spiderette(SpideretteSuits::Four),
    };
    let revision = if profile == SpiderProfile::FourSuit {
        SPIDER_4SUIT_SHUFFLE_REVISION
    } else {
        1
    };
    build(
        id,
        title,
        run_suits,
        false,
        revision,
        matches!(profile, SpiderProfile::TwoSuit | SpiderProfile::FourSuit),
    )
}
