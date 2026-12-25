use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wave", "Wave", None);

pub fn wave() -> Arc<GameSpec> {
    let row = |face_up| DealStep::OneEach {
        role: Tableau,
        face_up,
    };
    let mut spec = Table {
        opening: vec![row(true), row(false), row(true)],
        run: Link::ANY,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 8, Feed::Rows)
    }
    .spec(IDENTITY);
    spec.deal_row = Some(DealRowRule {
        width: DealRowWidth::LastOneOpen,
        per_pile: 2,
        ..DealRowRule::to(Tableau)
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wave, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Yukon,
    rules: RuleText {
        summary: "Every wave from the stock hides a card under an open one.",
        layout: "Eight columns have three cards each, with the middle one hidden. The other 80 cards are the stock.",
        objective: "Build the eight foundations up in suit from Ace to King.",
        stock: "Deal two cards onto each column, a hidden one and an open one on top. There are five such deals, and no redeal.",
        moves: &[
            "Build the columns down in alternating colours. Any open card moves with all the cards on top of it, if none of them is hidden.",
            "Any card or group can fill an empty column.",
            "A hidden card is turned up when it comes to the end of its column.",
        ],
        tip: "Each deal adds eight hidden cards. Turn up as many as you can before the next wave.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "unordered groups", "hidden cards", "stock rows"],
});
