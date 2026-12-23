use std::sync::Arc;

use super::builders::{build_fan, FanHomes, FanOpening, FanRules};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("shamrocks", "Shamrocks", None);
pub const SHAMROCKS: &str = IDENTITY.key;

pub fn shamrocks() -> Arc<GameSpec> {
    build_fan(
        IDENTITY,
        FanRules {
            rank: RankStep::Adjacent,
            suit: SuitRule::Any,
            empty: EmptyAccepts::None,
            capacity: Some(3),
            opening_bottom: Some(Rank::King),
            redeal: None,
            opening: FanOpening::FullDeck,
            homes: FanHomes::Suited,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, shamrocks, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(9)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Build four foundations while working within a three-card limit on each fan.",
        layout: "Seventeen fans start with three open cards, and one with a single card. Kings start at the bottom of their fan.",
        tip: "Keep enough nonempty fans to rearrange cards, since an emptied fan is gone for good.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "three card cap", "open tableau", "no redeal"],
    navigation: Navigation::Piles,
});
