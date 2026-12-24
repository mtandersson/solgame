use crate::games::klondike::table::{half_go_down, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("hospital-patience", "Hospital Patience", None);

pub fn hospital_patience() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Waste};
    let feed = Feed::Waste {
        draw: 3,
        redeals: Redeals::Unlimited,
    };
    let table = Table {
        opening: Vec::new(),
        ..Table::new(2, 0, feed)
    };
    let mut spec = table.spec(IDENTITY);
    spec.decks = 1;
    spec.rules
        .retain(|rule| (rule.from, rule.to) == (Waste, Foundation));
    half_go_down(&mut spec);
    for (home, i) in spec.zones_of(Foundation).into_iter().zip(0..) {
        spec.zones[home.index()].grid = (2 + i % 4, i / 4);
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, hospital_patience, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Turn three cards at a time and send them up from the Aces or down from the Kings.",
        layout: "The whole deck is the stock. Eight foundations wait for the Aces and the Kings.",
        objective: "Send all 52 cards to eight foundations. In each suit one goes up from the Ace and one goes down from the King. It does not matter where they meet.",
        stock: "Press the stock to turn three cards. Turn the waste over as often as you like.",
        moves: &[
            "The top card of the waste can go to a foundation.",
            "Cards do not come back from the foundations.",
        ],
        tip: "When a card fits two foundations, choose the one that lets the next card you can see follow it. Leaving a card also changes which cards come up in the next round.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["one waste", "draw three", "unlimited redeals", "up and down"],
    navigation: Navigation::Piles,
});
