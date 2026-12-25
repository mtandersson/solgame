use crate::games::klondike::table::{short_deck, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bad-seven", "Bad Seven", None);

pub fn bad_seven() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: [true, false, true, false, true, false, true]
            .map(|face_up| DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up,
            })
            .into(),
        empty: EmptyAccepts::Any,
        ..Table::new(2, 7, Feed::Rows)
    }
    .spec(IDENTITY);
    short_deck(&mut spec);
    spec.gather = Some(GatherRule {
        redeals: 1,
        heights: vec![10; 7],
        order: GatherOrder::Rows,
        cells: false,
        shuffled: true,
        with_stock: false,
        faces: GatherFaces::Alternating,
        first: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bad_seven, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Two short decks and one more chance.",
        layout: "Two decks without Twos to Sixes. Seven columns hold seven cards each: open and hidden cards take turns, and the last one is open. The other 15 cards are the stock.",
        stock: "Deal one open card onto every column: two full rows and a last single card. When the stock is empty you can, once, shuffle the columns and deal them again. Open and hidden rows take turns, and the last row is open.",
        tip: "The redeal hides fewer cards the more of them are home. Bring out all you can before you use it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "short deck", "alternating faces", "stock rows", "one redeal"],
    navigation: Navigation::Piles,
});
