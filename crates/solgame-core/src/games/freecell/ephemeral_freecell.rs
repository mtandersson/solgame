use super::classic::freecell;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("ephemeral-freecell", "Ephemeral FreeCell", None);

pub fn ephemeral_freecell() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(freecell());
    spec.rename(IDENTITY);
    let last = *spec.zones_of(Cell).last().expect("four cells");
    spec.zones[last.index()].vanishes = true;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ephemeral_freecell, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 430 }),
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell in which the last cell can be used only once.",
        layout: "The whole deck lies open in eight columns: four of seven cards and four of six. Three cells are ordinary, and the last one vanishes after use.",
        objective: "Build the four foundations up in suit from Ace to King.",
        stock: "There is no stock. All cards are on the table.",
        moves: &[
            "Build the columns down in alternating colours. Any card can fill an empty column.",
            "Each cell holds one card. When a card leaves the last cell, the cell is gone.",
            "The more cells and columns are empty, the more cards you can move together.",
        ],
        tip: "Fill the last cell only when it wins you a column or an Ace, or with a card that can stay there for long.",
    },
    difficulty: Difficulty::Hard,
    tags: &["open information", "temporary cells", "one-time cell"],
});
