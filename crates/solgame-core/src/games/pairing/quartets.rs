use super::fours::cells_for_fours;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("quartets", "Quartets", None);

pub fn quartets() -> Arc<GameSpec> {
    let mut spec = cells_for_fours(IDENTITY, 8);
    spec.deal = vec![DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: [vec![7; 4], vec![6; 4]].concat(),
        face_up_tail: 7,
    }];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quartets, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Bring the four cards of a rank to the four cells at the same time.",
        layout: "All cards lie open in eight columns, four with seven cards and four with six. The four cells are empty.",
        objective: "Bring all 52 cards to the foundation, four of a rank at a time.",
        moves: &[
            "Build columns up or down in alternating colours. King and Ace are neighbours.",
            "Move one card at a time, never a run. Any card can fill an empty column.",
            "Each of the four cells holds any one card, and you may play it back to the columns.",
            "Once the four cells hold four cards of the same rank, they go to the foundation together.",
        ],
        tip: "Do not fill the cells before all four cards of the rank are within reach. An empty column is worth much more than a cell.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["same rank", "four cells", "all cards open"],
    navigation: Navigation::Piles,
});
