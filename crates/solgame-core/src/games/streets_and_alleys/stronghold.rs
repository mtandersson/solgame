use super::builders::{open_castle, with_cell, with_suited_homes};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("stronghold", "Stronghold", None);
pub const STRONGHOLD: &str = IDENTITY.key;

pub fn stronghold() -> Arc<GameSpec> {
    let mut spec = with_suited_homes(open_castle(
        IDENTITY,
        &[7, 7, 7, 7, 6, 6, 6, 6],
        RankStep::Descending,
        SuitRule::Any,
    ));
    with_cell(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, stronghold, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::CastleCell),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Use a single holding cell to open up a fully visible game.",
        layout: "The first four columns start with seven cards and the other four with six. All cards are face up; the cell and foundations are empty.",
        tip: "Keep the cell free until a single held card can unlock a useful move.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open tableau", "one cell"],
    navigation: Navigation::Piles,
});
