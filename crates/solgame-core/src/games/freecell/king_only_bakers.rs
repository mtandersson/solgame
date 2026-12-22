use std::sync::Arc;

use super::bakers::bakers;
use super::cell_builders::{finish, to_cell};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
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
        stock: "There is no stock or redeal.",
        tip: "The number of empty cells, plus one, is your longest carry. Empty columns don't increase it.",
        objective: FOUNDATIONS,
        moves: &[
            "A valid tail descends in a single suit. It can land on the next higher card of that suit.",
            "Only a King or a tail starting with a King can fill an empty column.",
            "Each cell holds a single card. Cards can leave cells for the tableau or a foundation.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["suited building", "King-only gaps", "four cells"],
    navigation: Navigation::Piles,
});
