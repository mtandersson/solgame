use super::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("whitehorse", "Whitehorse", None);

pub fn whitehorse() -> Arc<GameSpec> {
    let table = Table {
        opening: vec![DealStep::one_each(Tableau)],
        takeback: true,
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Unlimited,
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    spec.refill = Some(RefillRule::one(Waste, Tableau).or(Stock));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    whitehorse,
    CatalogDetails {
        desktop: DesktopProfile::columns(Strip::SevenSuited),
        family: Family::Klondike,
        rules: RuleText {
            summary: "Seven single cards, and gaps that fill themselves.",
            layout:
                "Seven columns start with one open card each. The other 45 cards are the stock.",
            tip: "Look at the waste before you empty a column: its top card is what you will get.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["automatic refill", "draw three", "unlimited redeals"],
    },
);
