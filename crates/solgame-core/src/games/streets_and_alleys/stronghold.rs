use std::sync::Arc;

use super::builders::{finish, open_castle, with_suited_homes};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    EmptyAccepts, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep, SuitRule, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("stronghold", "Stronghold", None);
pub const STRONGHOLD: &str = IDENTITY.key;

pub fn stronghold() -> Arc<GameSpec> {
    let mut spec = with_suited_homes(open_castle(
        IDENTITY,
        &[7, 7, 7, 7, 6, 6, 6, 6],
        RankStep::Descending,
        SuitRule::Any,
    ));
    spec.zones
        .push(ZoneSpec::new("cell1", ZoneRole::Cell, Layout::Pile, (0, 0)).capacity(1));
    let tableau = spec.rules[0];
    let home = spec.rules[1];
    spec.rules.extend([
        MoveRule {
            to: ZoneRole::Cell,
            max_run: MaxRun::One,
            empty: EmptyAccepts::Any,
            onto: Link {
                rank: RankStep::Never,
                ..tableau.onto
            },
            ..tableau
        },
        MoveRule {
            from: ZoneRole::Cell,
            max_run: MaxRun::One,
            ..tableau
        },
        MoveRule {
            from: ZoneRole::Cell,
            ..home
        },
    ]);
    finish(spec)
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
