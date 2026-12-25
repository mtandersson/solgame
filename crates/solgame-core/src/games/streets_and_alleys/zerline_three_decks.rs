use crate::games::klondike::table::{equal, with_cells, Feed, Table, ANY_SUIT};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};
use ZoneRole::{Cell, Foundation, Stock, Tableau, Waste};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("zerline-three-decks", "Zerline (3 Decks)", None);

pub fn zerline_three_decks() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(8, 5, 5),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Rank(Rank::Queen),
        base: Rank::King,
        ..Table::new(
            3,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    with_cells(&mut spec, 1, 6);
    spec.rules
        .retain(|rule| (rule.from, rule.to) != (Waste, Cell));
    lay_out(&mut spec, Stock, row(1, (0., 0.)));
    lay_out(&mut spec, Waste, row(1, (1., 0.)));
    lay_out(&mut spec, Cell, row(1, (0., 1.5)));
    let homes = row(8, (2., 0.)).chain(row(4, (4., 1.)));
    lay_out(&mut spec, Foundation, homes);
    lay_out(&mut spec, Tableau, row(8, (2., 2.)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, zerline_three_decks, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Zerline with three decks and room for six cards on the side.",
        layout: "Eight columns hold five open cards each. The side stack is empty, and the other 116 cards are the stock.",
        objective: "Build each foundation in suit from the King over the Ace and the Two up to the Queen.",
        moves: &[
            "Build the columns down whatever the suit, one card at a time. Only a Queen can fill an empty column.",
            "The side stack takes any card from a column, one at a time, up to six. Only its top card can leave, to a column or a foundation.",
            "Cards from the waste go to the columns and the foundations, never to the side stack.",
        ],
        tip: "The stock is very long for eight columns. Keep a Queen ready for every column you empty.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "any suit", "Kings first", "single pass"],
    navigation: Navigation::Piles,
});
