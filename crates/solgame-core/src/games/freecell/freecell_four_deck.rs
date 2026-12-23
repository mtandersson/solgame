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
    BuiltinIdentity::new("freecell-four-deck", "FreeCell Four Deck", None);

pub fn freecell_four_deck() -> Arc<GameSpec> {
    let mut spec = enlarge(double_freecell_traditional(), IDENTITY, 4, 14);
    spec.zones.retain(|zone| zone.role != ZoneRole::Cell);
    spec.zones.extend((0..14).map(|i| cell(i, false)));
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, freecell_four_deck, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with four decks, 14 columns and 14 free cells.",
        layout: "Fourteen columns of open cards, fifteen in each of the first twelve and fourteen in the last two. Fourteen free cells and sixteen foundations start empty.",
        stock: "Every card is dealt face up at the start; there is no stock.",
        tip: "Cells fill up fast in a long game. Plan how each card leaves its cell before you park it there.",
        objective: "Move all 208 cards home: sixteen foundations from Ace to King, four in each suit.",
        moves: &[
            "Build columns downward in alternating colors.",
            "A free cell holds one card. Any card can fill an empty column.",
            "Empty cells and columns let you move a run of several cards in one go.",
            "Start a foundation with any Ace and build it up in that suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "open information", "fourteen cells"],
    navigation: Navigation::Piles,
});
