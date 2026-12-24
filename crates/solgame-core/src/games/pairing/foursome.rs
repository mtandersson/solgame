use super::fours::cells_for_fours;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("foursome", "Foursome", None);

pub fn foursome() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Stock, Tableau};
    let mut spec = cells_for_fours(IDENTITY, 6);
    spec.zones
        .push(ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)));
    let open = |role| DealStep::OneEach {
        role,
        face_up: true,
    };
    spec.deal = vec![open(Cell), open(Tableau), DealStep::REST];
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
        per_pile: 1,
        redeals: 0,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, foursome, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Quartets with six columns that grow from the stock.",
        layout: "One open card starts each of the six columns and lies in each of the four cells. The other 42 cards are the stock.",
        objective: "Bring all 52 cards to the foundation, four of a rank at a time.",
        moves: &[
            "Build columns up or down in alternating colours. King and Ace are neighbours.",
            "Move one card at a time, never a run. Any card can fill an empty column.",
            "Each of the four cells holds any one card, and you may play it back to the columns.",
            "Once the four cells hold four cards of the same rank, they go to the foundation together.",
        ],
        tip: "Empty the cells before you deal the next row, and build both up and down to keep the columns loose.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["same rank", "four cells", "rows from stock"],
    navigation: Navigation::Piles,
});
