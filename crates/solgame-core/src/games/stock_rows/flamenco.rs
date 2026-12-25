use crate::games::klondike::table::{equal, half_go_down, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("flamenco", "Flamenco", None);

pub fn flamenco() -> Arc<GameSpec> {
    let mut spec = Table {
        empty: EmptyAccepts::Any,
        opening: equal(8, 3, 3),
        takeback: true,
        ..Table::new(2, 8, Feed::Rows)
    }
    .spec(IDENTITY);
    half_go_down(&mut spec);
    let homes = [Rank::Ace, Rank::King].map(|rank| {
        Suit::ALL.map(|suit| DealStep::SpecificCard {
            role: ZoneRole::Foundation,
            card: Card { rank, suit },
            face_up: true,
        })
    });
    spec.deal.splice(0..0, homes.into_iter().flatten());
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, flamenco, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Gypsy with open cards, where half of the foundations go down.",
        layout: "One Ace and one King of each suit start the foundations. Eight columns hold three open cards each. The other 72 cards are the stock.",
        objective: "Build one foundation of each suit up from Ace to King, and one down from King to Ace.",
        tip: "Middle cards have two ways home. Keep the runs that lead to the longer foundation short.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "open tableau", "both ways", "stock rows"],
    navigation: Navigation::Piles,
});
