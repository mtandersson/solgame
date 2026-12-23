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
        stock: "All 52 cards are in the columns. There is no stock or redeal.",
        tip: "Pick a common foundation start that is within reach in several suits.",
        objective: "Build four suited 13-card foundations, all starting at the same chosen rank.",
        moves: &[
            "Build up or down by one rank in the same suit. Ace and King are neighbours in either direction.",
            "Any available single card can fill an empty column.",
            "Drag a linked stack if there is a separate empty column to park each top card.",
            "The first card sent home sets the start for every suit. Build each home up in suit, wrapping from King to Ace.",
            "Foundation cards cannot return to the columns.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open tableau", "single card"],
    navigation: Navigation::Piles,
});
