use super::builders::{home, link, one, stock_game};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("napoleons-tomb", "Napoleon’s Tomb", None);

pub fn napoleons_tomb() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Waste};
    let mut spec = stock_game(IDENTITY, 1, 0);
    let up = link(RankStep::Ascending, SuitRule::Any);
    let round = link(RankStep::DescendingRoundFrom(Rank::Six), SuitRule::Any);
    let corners = [(3, 0), (5, 0), (3, 2), (5, 2)];
    spec.zones.push(home(0, Rank::Six, round, 24, (4, 1)));
    spec.zones.extend(
        (1..)
            .zip(corners)
            .map(|(i, grid)| home(i, Rank::Seven, up, 7, grid)),
    );
    let sides = [(4, 0), (3, 1), (5, 1), (4, 2)];
    spec.zones.extend(
        (1..).zip(sides).map(|(i, grid)| {
            ZoneSpec::new(format!("cell{i}"), Cell, Layout::Pile, grid).capacity(1)
        }),
    );
    spec.deal = vec![
        DealStep::OneEach {
            role: Waste,
            face_up: true,
        },
        DealStep::REST,
    ];
    let never = link(RankStep::Never, SuitRule::Any);
    spec.rules = vec![
        one(Waste, Foundation, never),
        one(Cell, Foundation, never),
        one(Waste, Cell, never),
    ];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, napoleons_tomb, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Low cards go four times round in the middle, high cards go up in the corners.",
        layout: "One foundation lies in the middle, with a cell on each of its four sides and a foundation at each corner. All start empty. One open card lies on the waste, and the other 51 are the stock.",
        objective: "Build the middle foundation down from Six to Ace four times in a row, and the four others up from Seven to King. Suits do not matter.",
        tip: "Keep the cells for the low cards that come next in the middle. High cards have four places to go.",
        moves: &[
            "The top card of the waste goes to a foundation or to an empty cell.",
            "A cell holds one card, which can only go to a foundation.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one pass", "four cells", "any suit"],
    navigation: Navigation::Piles,
});
