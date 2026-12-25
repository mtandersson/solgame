use super::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("half-klondike", "Half Klondike", None);

pub fn half_klondike() -> Arc<GameSpec> {
    let mut spec = Table {
        takeback: true,
        ..Table::new(
            1,
            4,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .spec(IDENTITY);
    spec.run_suits = Some(vec![Suit::Hearts, Suit::Spades]);
    let homes = spec.zones_of(Foundation);
    for home in &homes[..2] {
        spec.zones[home.index()].fixed_suit = None;
    }
    spec.zones.drain(homes[2].index()..=homes[3].index());
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, half_klondike, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike with 26 cards: hearts and spades only.",
        layout: "Four columns hold one to four cards, each with only its last card open. The other 16 cards are the stock.",
        objective: "Build two foundations up from Ace to King, one with the hearts and one with the spades.",
        tip: "Each card has just one place in the columns, so a card that lies there blocks the column until its partner comes.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["half a deck", "draw one", "unlimited redeals"],
});
