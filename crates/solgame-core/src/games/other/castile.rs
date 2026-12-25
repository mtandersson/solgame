use crate::games::klondike::table::{
    equal, play_from_reserves, with_reserves, Feed, Table, ANY_SUIT,
};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("castile", "Castile", None);

pub fn castile() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(8, 3, 3),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::One,
        ..Table::new(1, 8, Feed::Nothing)
    }
    .spec(IDENTITY);
    with_reserves(&mut spec, 4, 7);
    play_from_reserves(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, castile, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Bristol with every card in sight.",
        layout: "Eight columns have three open cards each. The other 28 cards lie open in four reserves of seven.",
        tip: "The reserves only get shorter. Empty the one that holds the low cards first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open information", "reserves", "any suit", "single cards"],
});
