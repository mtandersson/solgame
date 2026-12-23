use std::sync::Arc;

use super::builders::{finish, open_castle, with_suited_homes};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("chessboard", "Chessboard", None);
pub const CHESSBOARD: &str = IDENTITY.key;

pub fn chessboard() -> Arc<GameSpec> {
    let mut spec = with_suited_homes(open_castle(
        IDENTITY,
        &[6, 6, 5, 5, 5, 5, 5, 5, 5, 5],
        RankStep::AdjacentWrap,
        SuitRule::Same,
    ));
    let home = &mut spec.rules[1];
    home.onto.rank = RankStep::AscendingWrap;
    home.empty = EmptyAccepts::SharedFoundationBase;
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chessboard, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::CastleHomes(10)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Choose the first foundation rank and build round the ends of the ranks.",
        layout: "Ten fully exposed columns start with six cards in each of the first two and five in each of the others. All four foundations are empty.",
        tip: "Pick a common foundation start that is within reach in several suits.",
        objective: "Build four suited foundations up from the rank of the first card you send home, with the Ace after the King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open tableau", "single card"],
    navigation: Navigation::Piles,
});
