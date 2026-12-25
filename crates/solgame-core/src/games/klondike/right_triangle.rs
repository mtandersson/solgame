use crate::games::klondike::table::{Feed, Table, ANY_SUIT, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("right-triangle", "Right Triangle", None);

pub fn right_triangle() -> Arc<GameSpec> {
    let mut spec = Table {
        takeback: true,
        ..Table::new(2, 10, Feed::Rows)
    }
    .spec(IDENTITY);
    let stock = spec.zones_of(ZoneRole::Stock)[0];
    let pocket = ZoneSpec::new("pocket", ZoneRole::Cell, Layout::FanDown, (10, 1))
        .capacity(104)
        .opens_after(stock);
    spec.zones.push(pocket);
    let exits = spec
        .rules
        .iter()
        .filter(|rule| rule.from == ZoneRole::Tableau);
    let exits: Vec<_> = exits
        .map(|rule| MoveRule {
            from: ZoneRole::Cell,
            max_run: MaxRun::One,
            ..*rule
        })
        .collect();
    spec.rules.extend(exits);
    spec.rules.push(MoveRule {
        from: ZoneRole::Tableau,
        to: ZoneRole::Cell,
        max_run: MaxRun::One,
        run: SAME_SUIT,
        onto: Link {
            rank: RankStep::Any,
            ..ANY_SUIT
        },
        empty: EmptyAccepts::Any,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, right_triangle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Brazilian with a pocket that opens when the stock has run out.",
        layout: "Ten columns hold one to ten cards, each with only its last card open. The other 49 cards are the stock. A pocket beside the columns stays closed until the stock is empty.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together. Only a King, or a run headed by a King, can fill an empty column.",
            "Once the stock is empty, any single card can go from a column to the pocket. The last card in the pocket can go back to a column or on to a foundation.",
            "The top card of a foundation can go back to a column where it fits.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "The pocket takes as many cards as you like, but only the last one can leave it. Put high cards in first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "hidden cards", "stock rows", "pocket"],
    navigation: Navigation::Piles,
});
