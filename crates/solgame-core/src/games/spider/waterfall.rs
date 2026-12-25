use super::table::Finish;
use super::table::{Table, ANY_SUIT, ROWS};
use crate::games::prelude::*;
use ZoneRole::Foundation;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("waterfall", "Waterfall", None);

pub fn waterfall() -> Arc<GameSpec> {
    let mut spec = Table {
        run: ANY_SUIT,
        finish: Finish::Singles,
        rows: Some(ROWS),
        ..Table::spider(2, vec![(4, 4); 8])
    }
    .spec(IDENTITY);
    let first = spec
        .first_of(Foundation)
        .expect("the recipe has foundations");
    let mut place = 0;
    spec.zones.retain(|zone| {
        place += 1;
        zone.role != Foundation || place == first.index() + 1
    });
    let home = &mut spec.zones[first.index()];
    home.fixed_suit = None;
    home.capacity = Some(104);
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Foundation) {
        rule.onto = Link {
            rank: RankStep::AscendingSuitAfterSuit,
            ..Link::ANY
        };
        rule.empty = EmptyAccepts::Card(Card {
            rank: Rank::Ace,
            suit: Suit::Clubs,
        });
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, waterfall, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "All 104 cards go home on one pile, suit after suit.",
        layout: "Eight columns hold four open cards each. The other 72 cards are the stock.",
        objective: "Build a single foundation: the clubs from Ace to King, then the spades, the hearts and the diamonds, and all four once more.",
        stock: "Deal one open card onto each column, empty ones too. There are nine rows and no redeal.",
        moves: &[
            "Build the columns down whatever the suit. Cards in sequence move together.",
            "Any card or run can fill an empty column.",
            "No card comes back from the foundation.",
        ],
        tip: "Only one card at a time is wanted, and it can lie anywhere. Join the columns into long runs before you deal, so that no row covers loose cards.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "one foundation", "any suit", "stock rows"],
    navigation: Navigation::Piles,
});
