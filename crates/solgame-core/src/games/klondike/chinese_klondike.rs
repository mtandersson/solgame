use crate::games::klondike::table::{Feed, Table, OTHER_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("chinese-klondike", "Chinese Klondike", None);

pub fn chinese_klondike() -> Arc<GameSpec> {
    let mut spec = Table {
        onto: OTHER_SUIT,
        run: OTHER_SUIT,
        takeback: true,
        ..Table::new(
            3,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .spec(IDENTITY);
    spec.run_suits = Some([Suit::Spades, Suit::Hearts, Suit::Diamonds].repeat(3));
    let last = spec.zones_of(ZoneRole::Foundation)[8].index();
    spec.zones.drain(last + 1..last + 4);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chinese_klondike, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike with three decks and only three suits.",
        layout: "Three decks without clubs. Twelve columns hold one to twelve cards, each with only its last card open. The other 39 cards are the stock.",
        objective: "Build the nine foundations up in suit from Ace to King.",
        tip: "Every card fits on two suits. Mix them freely, but keep the runs short that hide the most cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["three decks", "three suits", "any other suit", "unlimited redeals"],
    navigation: Navigation::Piles,
});
