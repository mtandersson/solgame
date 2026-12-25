use super::table::{equal, play_from_reserves, short_deck, Feed, Table, ANY_SUIT, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("thirty", "Thirty", None);

pub fn thirty() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(6, 5, 5),
        onto: ANY_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(1, 6, Feed::Nothing)
    }
    .spec(IDENTITY);
    spec.zones
        .extend(ZoneSpec::row("reserve", Reserve, Layout::Pile, 2, (0, 0)));
    spec.deal.push(DealStep::one_each(Reserve));
    play_from_reserves(&mut spec);
    short_deck(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, thirty, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Thirty cards in six columns, and two in reserve.",
        layout: "Six open columns of five cards and two open reserve cards. The deck has no Twos to Sixes, and the Seven follows the Ace.",
        tip: "Build in suit where you can, since only such cards move together.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["32 cards", "open tableau", "two reserve cards", "no stock"],
});
