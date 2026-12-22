use std::sync::Arc;

use super::builders::{build_fan, FanHomes, FanOpening, FanRules};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bear-river", "Bear River", None);
pub const BEAR_RIVER: &str = IDENTITY.key;

pub fn bear_river() -> Arc<GameSpec> {
    build_fan(
        IDENTITY,
        FanRules {
            rank: RankStep::AdjacentWrap,
            suit: SuitRule::Same,
            empty: EmptyAccepts::None,
            capacity: Some(3),
            opening_bottom: None,
            redeal: None,
            opening: FanOpening::DealtHomeBase,
            homes: FanHomes::SuitedWrapping,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bear_river, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(9)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Build in both directions in shallow suited fans; the dealt home card sets your starting rank.",
        layout: "Fifteen fans have three face-up cards and the last three have two. The last dealt card goes in its suit's foundation.",
        stock: "There is no stock or redeal.",
        tip: "The three short starting fans are your only reusable gaps. Save one for a blocked suit.",
        objective: "Move all 52 cards home by building up in each suit for one full rank cycle.",
        moves: &[
            "A fan holds at most three cards. An ordinary move takes one top card up or down by one in its suit; King and Ace are neighbours.",
            "Any single card can fill an empty fan that began with two cards. The other empty fans stay closed.",
            "Drag a linked stack if each top card can park in its own empty short fan and the destination has room.",
            "Each empty home starts at the same rank as the dealt home card. The suited sequence wraps from King to Ace.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "three-card capacity", "dealt base"],
    navigation: Navigation::Piles,
});
