use super::builders::line;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("hit-or-miss", "Hit or Miss", None);

pub fn hit_or_miss() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Waste};
    let zones = vec![
        ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", Waste, Layout::Pile, (1, 0)),
        ZoneSpec::new("foundation1", Foundation, Layout::Pile, (3, 0)),
    ];
    let spec = GameSpec {
        zones,
        deal: vec![DealStep::REST],
        rules: vec![line(Waste, Foundation, RankStep::Any, EmptyAccepts::Any)],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Unlimited,
        }),
        course: Some(Course::Calls),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, hit_or_miss, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Call Ace, Two, Three as you turn the cards, and keep those that match.",
        layout: "The whole deck is the stock. There is one foundation.",
        objective: "Bring all 52 cards to the foundation.",
        stock: "Press the stock to turn one card. Turn the waste over as often as you like, until two rounds in a row go by without a hit.",
        moves: &[
            "The game calls a rank for each card that you turn: Ace for the first, then Two and so on up to King, and then Ace again.",
            "A card of the rank that is called is a hit and can go to the foundation. The suits do not matter.",
        ],
        tip: "This is a game of pure luck, and one of the hardest to win. Every hit changes which rank meets which card in the next round.",
    },
    difficulty: Difficulty::Hard,
    tags: &["luck", "counting", "unlimited redeals"],
    navigation: Navigation::Piles,
})
.also_called(&["Treize", "Roll Call"]);
