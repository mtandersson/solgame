use super::eight_steps::calculation_with_eight;
use super::two_way::{columns, finished, one_column_at_a_time};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("senior-wrangler", "Senior Wrangler", None);

pub fn senior_wrangler() -> Arc<GameSpec> {
    let mut spec = calculation_with_eight(IDENTITY);
    spec.zones
        .retain(|zone| matches!(zone.role, Foundation | Stock));
    spec.stock = None;
    spec.rules.clear();
    spec.deal.truncate(1);
    columns(&mut spec, 8, 8, 12, 12);
    for zone in spec.zones.iter_mut().filter(|zone| zone.role == Tableau) {
        zone.grid.0 += 3;
    }
    spec.gather = Some(one_column_at_a_time(8, 12));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, senior_wrangler, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Eight foundations with eight different steps, fed from eight columns that are dealt out one by one.",
        layout: "The eight foundations start at the ranks from Ace to 8. The other 96 cards form eight open columns of twelve.",
        objective: "Build the eight foundations to thirteen cards each, ending at King.",
        stock: "You may redeal eight times (D). The first redeal takes up the first column and deals its cards from the bottom one up, one to each column, starting at its own place. The next redeal does the same with the second column, and so on to the last.",
        moves: &[
            "From left to right, the foundations add 1 to 8 to the top rank. Subtract 13 if the sum passes King. Suits do not matter.",
            "The last card of each column can go to a foundation. There is no building on the columns, and empty columns are not filled.",
        ],
        tip: "Before a redeal, look at the first cards of the column that is to be dealt out. They cover the cards next to it.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "arithmetic", "no building", "eight redeals"],
});
