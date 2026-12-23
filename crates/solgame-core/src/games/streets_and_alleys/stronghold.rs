use std::sync::Arc;

use super::builders::{finish, open_castle, with_suited_homes};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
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
        stock: "There is no stock or redeal.",
        tip: "Keep the cell free until a single held card can unlock a useful move.",
        objective: FOUNDATIONS,
        moves: &[
            "Build down by one rank, ignoring suit. The cell holds one card, which can later play to a column or foundation. The cell does not count as a spare column.",
            "Any available single card can fill an empty column.",
            "Drag a linked stack if there is a separate empty column to park each top card.",
            "Build each foundation up from Ace to King in its own suit.",
            "Foundation cards cannot return to the columns.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open tableau", "one cell"],
    navigation: Navigation::Piles,
});
