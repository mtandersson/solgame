use crate::games::klondike::table::{dealt_base, Feed, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sally", "Sally", None);

pub fn sally() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..ALTERNATING
    };
    let mut spec = Table {
        onto: down,
        run: down,
        empty: EmptyAccepts::BelowFoundationBase,
        takeback: true,
        ..Table::new(
            2,
            9,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .spec(IDENTITY);
    dealt_base(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sally, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Double Klondike where the first card dealt says where the foundations start.",
        layout: "One card starts its foundation and sets the starting rank for all eight. Nine columns hold one to nine cards, each with only its last card open. The other 58 cards are the stock.",
        tip: "The rank below the first card plays the part of the King here. Look for such a card before you empty a column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "dealt base rank", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
