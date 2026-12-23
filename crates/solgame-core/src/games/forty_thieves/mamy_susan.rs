use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, Layout, MaxRun, MoveRule, Redeals, ZoneRole, ZoneSpec,
};
use crate::games::klondike::table::{equal, validated, Feed, Table};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("mamy-susan", "Mamy Susan", None);

pub fn mamy_susan() -> Arc<GameSpec> {
    use ZoneRole::{Reserve, Tableau};
    let opening = [
        vec![DealStep::OpenTails {
            role: Reserve,
            columns: vec![(5, 1)],
        }],
        equal(10, 4, 4),
    ]
    .concat();
    let table = Table {
        opening,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    spec.zones
        .push(ZoneSpec::new("reserve", Reserve, Layout::Pile, (10, 0)));
    let exits: Vec<_> = spec
        .rules
        .iter()
        .filter(|rule| rule.from == Tableau)
        .map(|rule| MoveRule {
            from: Reserve,
            max_run: MaxRun::One,
            ..*rule
        })
        .collect();
    spec.rules.extend(exits);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, mamy_susan, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "A French Forty Thieves with five cards kept aside.",
        layout: "Five cards form the reserve, with only the top one open. Ten columns hold four open cards each. The other 59 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "The reserve hides four cards. Play its top card whenever it fits.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down in alternating colours.",
            "Cards move one at a time. A run moves in one step when empty columns could carry it card by card.",
            "An empty column takes any single card.",
            "The top card of the reserve goes to a column or home, and the next one turns up. Nothing is placed in the reserve.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "alternating colours"],
    navigation: Navigation::Piles,
});
