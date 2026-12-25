use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fifteen-rush", "Fifteen Rush", None);

pub fn fifteen_rush() -> Arc<GameSpec> {
    let feed = Feed::Waste {
        draw: 3,
        redeals: Redeals::Unlimited,
    };
    let mut spec = Table::new(1, 7, feed).spec(IDENTITY);
    spec.zones.retain(|zone| zone.role != Foundation);
    let discard = ZoneSpec::new("discard", Discard, Layout::Pile, (6, 0));
    spec.zones.push(discard);
    spec.rules.clear();
    spec.pair = Some(PairRule {
        // Two Aces make two.
        matching: PairMatch::EitherSum(15, 2),
        reach: PairReach::Any,
        single: SingleRemoval::Never,
        from: vec![Tableau, Waste],
        to: Discard,
    });
    spec.refill = Some(RefillRule::one(Stock, Tableau).or(Waste));
    spec.win = WinRule::AllCardsIn(Discard);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fifteen_rush, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pairs of fifteen on the table of Klondike.",
        layout: "Seven columns have one to seven cards, with only the last one open. The other 24 cards are the stock.",
        objective: "Take away all cards in pairs that add up to fifteen, or as two Aces.",
        stock: "Turn three cards at a time to the waste. You can turn the waste over as often as you like.",
        moves: &[
            "Take away two open cards that add up to fifteen: King and Two, Queen and Three, Jack and Four, Ten and Five, Nine and Six, or Eight and Seven. Two Aces also make a pair.",
            "The last card of each column and the top card of the waste can be paired.",
            "An empty column takes the next card of the stock at once, or the top card of the waste if the stock is empty.",
        ],
        tip: "Turn up hidden cards first. The longest columns hold the most, so take pairs from them when you can choose.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["pairs", "sum fifteen", "draw three", "unlimited redeals"],
});
