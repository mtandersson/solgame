use std::sync::Arc;

use super::cell_builders::cell;
use super::double_freecell_traditional::double_freecell_traditional;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, ZoneRole};
use crate::games::large::{enlarge, finish};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-freecell", "Triple FreeCell", None);

pub fn triple_freecell() -> Arc<GameSpec> {
    let mut spec = enlarge(double_freecell_traditional(), IDENTITY, 3, 13);
    spec.zones.retain(|zone| zone.role != ZoneRole::Cell);
    spec.zones.extend((0..10).map(|i| cell(i, false)));
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_freecell, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with three decks, 13 columns and 10 free cells.",
        layout: "Thirteen columns of twelve open cards. Ten free cells and twelve foundations start empty.",
        tip: "Cells fill up fast in a long game. Plan how each card leaves its cell before you park it there.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "open information", "ten cells"],
    navigation: Navigation::Piles,
});
