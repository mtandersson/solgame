use super::interregnum::interregnum;
use super::two_way::one_column_at_a_time;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("primrose", "Primrose", None);

pub fn primrose() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(interregnum());
    spec.rename(IDENTITY);
    spec.deal_row = None;
    spec.deal = vec![
        DealStep::one_each(Reserve),
        DealStep::open(Tableau, vec![12; 8]),
    ];
    spec.gather = Some(one_column_at_a_time(8, 12));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, primrose, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 340 }),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Interregnum with the whole deck on the table from the start.",
        layout: "Eight open indicators sit above eight empty foundations. The other 96 cards form eight open columns of twelve.",
        objective: "Complete each thirteen-card foundation with its paired indicator.",
        stock: "You may redeal eight times (D). The first redeal takes up the first column and deals its cards from the bottom one up, one to each column, starting at its own place. The next redeal does the same with the second column, and so on to the last.",
        moves: &[
            "Start with the rank above the indicator: a King indicator starts at Ace. Build upward by rank without regard to suit, wrapping through Ace.",
            "The last card of each column can go to a foundation, but the exact indicator above that foundation is the only legal thirteenth card.",
            "There is no building on the columns, and empty columns are not filled.",
        ],
        tip: "All cards are in sight. Redeal only when no foundation can go on, because every redeal buries something.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "indicators", "no building", "eight redeals"],
});
