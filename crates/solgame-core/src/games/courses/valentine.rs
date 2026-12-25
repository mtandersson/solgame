use super::builders::line;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("valentine", "Valentine", None);

pub fn valentine() -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau, Waste};
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", Waste, Layout::Pile, (1, 0)).capacity(1),
    ];
    zones.extend(ZoneSpec::columns(4));
    let down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let one = |role| DealStep::OneEach {
        role,
        face_up: true,
    };
    let build = |from| MoveRule {
        max_run: MaxRun::Unlimited,
        run: down,
        onto: down,
        ..line(from, Tableau, RankStep::Any, EmptyAccepts::None)
    };
    let spec = GameSpec {
        zones,
        deal: vec![one(Tableau), one(Waste), DealStep::REST],
        rules: vec![build(Tableau), build(Waste)],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        refill: Some(RefillRule {
            count: 1,
            from: Waste,
            to: Tableau,
            fallback: Some(Stock),
        }),
        gather: Some(GatherRule {
            redeals: GatherRule::NO_LIMIT,
            heights: vec![1; 4],
            order: GatherOrder::UnderStock,
            cells: false,
            shuffled: false,
            with_stock: true,
            faces: GatherFaces::Open,
            first: None,
        }),
        win: WinRule::SortedColumns(down),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, valentine, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Let the deck go round until the suits have sorted themselves.",
        layout: "One open card starts each of four columns, and one lies on the waste. The other 47 cards are the stock.",
        objective: "Sort the cards into four columns, each from King down to Ace in one suit.",
        stock: "Press the stock to turn one card, if the waste is empty. Otherwise the four columns go under the stock without a shuffle. The card on the waste then starts the first column, and new cards start the others and the waste.",
        moves: &[
            "Build the columns down in suit. The card on the waste and runs from the columns can move.",
            "An empty column is filled at once by the card on the waste, or from the stock if the waste is empty.",
        ],
        tip: "The order never changes by itself. If the same cards keep coming back together, leave one of them unplayed for a round, and the rest will meet others.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["one waste", "unlimited redeals", "luck", "slow"],
    navigation: Navigation::Piles,
});
