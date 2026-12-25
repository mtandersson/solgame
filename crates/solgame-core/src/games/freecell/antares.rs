use super::table::{Table, SAME_SUIT};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("antares", "Antares", None);

pub fn antares() -> Arc<GameSpec> {
    let mut spec = Table::new(1, 8, 4).spec(IDENTITY);
    // The right half follows the rules of Scorpion.
    for column in spec.zones_of(Tableau).into_iter().skip(4) {
        let column = &mut spec.zones[column.index()];
        column.onto_override = Some(SAME_SUIT);
        column.run_override = Some(Link::ANY);
        column.empty_override = Some(EmptyAccepts::Rank(Rank::King));
    }
    lay_out(&mut spec, Cell, row(4, (0., 0.)));
    lay_out(&mut spec, Foundation, row(4, (4.5, 0.)));
    let halves = row(4, (0., 1.25)).chain(row(4, (4.5, 1.25)));
    lay_out(&mut spec, Tableau, halves);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, antares, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Half FreeCell and half Scorpion.",
        layout: "The whole deck lies open in eight columns: four of seven cards on the left and four of six on the right. Four cells start empty.",
        objective: "Build the four foundations up in suit from Ace to King.",
        stock: "There is no stock. All cards are on the table.",
        moves: &[
            "Build the four columns on the left down in alternating colours. Any card can fill one of them when it is empty.",
            "Build the four columns on the right down in suit. Only a King can fill one of them when it is empty.",
            "From the left, cards in sequence move together, as many as the empty cells and columns allow. From the right, any card moves with all the cards on top of it.",
            "Cards may cross from one half to the other if they fit there. Each cell holds one card.",
        ],
        tip: "Bring a card to the right half to carry a mixed pile, and to the left half to keep colours in turn.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["open information", "temporary cells", "two halves"],
});
