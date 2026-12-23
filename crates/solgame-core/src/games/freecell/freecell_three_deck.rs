use std::sync::Arc;

use super::cell_builders::cell;
use super::double_freecell_traditional::double_freecell_traditional;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, ZoneRole};
use crate::games::large::{enlarge, finish};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("freecell-three-deck", "FreeCell Three Deck", None);

pub fn freecell_three_deck() -> Arc<GameSpec> {
    let mut spec = enlarge(double_freecell_traditional(), IDENTITY, 3, 12);
    spec.zones.retain(|zone| zone.role != ZoneRole::Cell);
    spec.zones.extend((0..12).map(|i| cell(i, false)));
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, freecell_three_deck, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with three decks, 12 columns and 12 free cells.",
        layout: "Twelve columns of thirteen open cards. Twelve free cells and twelve foundations start empty.",
        tip: "Cells fill up fast in a long game. Plan how each card leaves its cell before you park it there.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "open information", "twelve cells"],
    navigation: Navigation::Piles,
});
