use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    EmptyAccepts, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep, Redeals, ZoneRole, ZoneSpec,
};
use crate::games::klondike::table::{equal, homes_first, validated, Feed, Table, SAME_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("jacks-in-the-box", "Jacks in the Box", None);

pub fn jacks_in_the_box() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Tableau, Waste};
    let table = Table {
        opening: homes_first(Rank::Jack, 2, equal(6, 1, 1)),
        base: Rank::Jack,
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::FreeCells,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            6,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    spec.zones.extend((0..4).map(|i| {
        ZoneSpec::new(format!("cell{}", i + 1), Cell, Layout::Pile, (6 + i, 1)).capacity(1)
    }));
    let exits: Vec<_> = spec
        .rules
        .iter()
        .filter(|rule| rule.from == Waste)
        .map(|rule| MoveRule {
            from: Cell,
            ..*rule
        })
        .collect();
    let into_cell = [Tableau, Waste].map(|from| MoveRule {
        from,
        to: Cell,
        max_run: MaxRun::One,
        run: SAME_SUIT,
        onto: Link {
            rank: RankStep::Never,
            ..SAME_SUIT
        },
        empty: EmptyAccepts::Any,
    });
    spec.rules.extend(exits);
    spec.rules.extend(into_cell);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, jacks_in_the_box, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Six columns, four cells, and foundations that begin with Jacks.",
        layout: "The eight Jacks start the foundations. Six columns hold one open card each, four cells are empty, and the other 90 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "Keep a cell free for a waste card that hides something you need.",
        objective: "Build eight suited foundations up from Jack to Ten, two in each suit. The Ace follows the King.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Each cell holds one card.",
            "Cards move one at a time. A run moves in one step when the free cells and empty columns could carry it.",
            "An empty column takes any single card.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "four cells", "jacks dealt"],
    navigation: Navigation::Piles,
});
