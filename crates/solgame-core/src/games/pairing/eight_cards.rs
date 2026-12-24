use super::grid_builders::grid;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eight-cards", "Eight Cards", None);

pub fn eight_cards() -> Arc<GameSpec> {
    let court = SingleRemoval::From(Rank::Jack);
    let mut spec = grid(IDENTITY, 8, 4, PairMatch::Sum(11), PairReach::Any, court);
    for (zone, column) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role != ZoneRole::Tableau)
        .zip(0..)
    {
        zone.grid = (4, 2 * column);
    }
    let waste = ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (4, 1));
    spec.zones.push(waste.capacity(1));
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(0),
    });
    spec.most_draws = Some(2);
    if let Some(pair) = &mut spec.pair {
        pair.from.push(ZoneRole::Waste);
    }
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eight_cards, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Even),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Pair cards that add up to eleven, with a ninth card to help you out twice.",
        layout: "Eight open cards lie in two rows of four. The other 44 cards are the stock.",
        objective: "Remove all 52 cards.",
        stock: "A new card from the stock takes the place of each card that leaves the rows. Twice in the game you may press the stock to turn up a ninth card beside them. It must be paired or removed before you turn up another.",
        moves: &[
            "Remove two cards that add up to 11, such as an Ace and a 10. The suits do not matter.",
            "Remove a Jack, a Queen or a King alone.",
        ],
        tip: "Take court cards at once, because each makes room for a new card. Save the ninth card until nothing else can be removed.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 11", "pairs", "court cards"],
    navigation: Navigation::Piles,
})
.also_called(&["Acht Karten"]);
