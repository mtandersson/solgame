use super::builders::with_decks;
use super::storehouse::storehouse;
use crate::games::klondike::table::homes_first;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("double-storehouse", "Double Storehouse", None);

pub fn double_storehouse() -> Arc<GameSpec> {
    let mut spec = with_decks(storehouse(), IDENTITY, 2, 4, 19);
    let columns = spec
        .deal
        .drain(..)
        .filter(|step| {
            !matches!(
                step,
                DealStep::Heights {
                    role: Foundation,
                    ..
                }
            )
        })
        .collect();
    spec.deal = homes_first(Rank::Two, 2, columns);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_storehouse, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Canfield,
    rules: RuleText {
        summary: "Storehouse with two decks and a larger store.",
        layout: "The eight Twos start the foundations. The storehouse holds nineteen cards with only the top one open. Four columns start with one open card each, and the other 73 cards are the stock.",
        tip: "The storehouse fills every gap. Keep the columns moving until it is empty.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "same suit", "two redeals"],
});
