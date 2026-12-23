use std::sync::Arc;

use super::bakers::bakers;
use super::cell_builders::{finish, to_cell};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::*;
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("king-only-bakers-game", "King Only Baker’s Game", None);
pub const KING_ONLY_BAKERS: &str = IDENTITY.key;

pub fn king_only_bakers() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(bakers());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.empty = EmptyAccepts::Rank(Rank::King);
            if rule.from == ZoneRole::Tableau {
                rule.max_run = MaxRun::FreeCellsOnly;
            }
        }
    }
    spec.rules.push(to_cell(ZoneRole::Cell, false));
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, king_only_bakers, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::Cells),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build suited runs and save empty columns for Kings.",
        layout: "Eight open columns receive seven or six cards each; all four cells and foundations start empty.",
        tip: "The number of empty cells, plus one, is your longest carry. Empty columns don't increase it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["suited building", "King-only gaps", "four cells"],
    navigation: Navigation::Piles,
});
