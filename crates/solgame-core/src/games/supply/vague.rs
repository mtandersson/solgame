use super::builders::{builds, game, homes, piles, stock_rest, suited, up};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("vague", "Vague", None);

pub fn vague() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Tableau};
    let mut spec = game(IDENTITY, 1);
    spec.stock = None;
    spec.zones = vec![ZoneSpec::stock((0, 0))];
    spec.zones
        .extend(homes((2..6).map(|column| (column, 0)), true));
    let places = (1..4).flat_map(|row| (0..6).map(move |column| (column, row)));
    spec.zones
        .extend(piles(Tableau, "tableau", places, Some(1)));
    spec.deal = vec![up(Tableau), stock_rest()];
    spec.rules = builds(
        [Tableau],
        Foundation,
        suited(RankStep::AscendingWrap),
        EmptyAccepts::Any,
    );
    spec.refill = Some(RefillRule {
        count: 1,
        from: Stock,
        to: Tableau,
        fallback: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, vague, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Eighteen open cards, and every suit starts with the card you choose.",
        layout: "Eighteen open cards lie in three rows of six. The other 34 are the stock, and four foundations start empty.",
        tip: "Start a suit with a card whose next ranks already lie open. Every card you play home brings a new one.",
        objective: "Build one foundation for each suit, thirteen cards up. Any card can start its suit, and an Ace goes on a King.",
        moves: &[
            "Every open card can go to its foundation, and nowhere else.",
            "The next card of the stock takes the empty place at once. When the stock is empty, places stay empty.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["eighteen places", "same suit", "free start"],
    navigation: Navigation::Piles,
});
