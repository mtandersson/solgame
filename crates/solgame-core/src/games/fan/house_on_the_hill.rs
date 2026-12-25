use super::house_in_the_wood::house_in_the_wood;
use crate::games::klondike::table::half_go_down;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("house-on-the-hill", "House on the Hill", None);

pub fn house_on_the_hill() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(house_in_the_wood());
    spec.rename(IDENTITY);
    half_go_down(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, house_on_the_hill, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "House in the Wood with half of the foundations going down from the King.",
        layout: "The whole deck lies in 35 open fans: three cards in each, and two in the last one.",
        tip: "High cards are as useful as low ones now. Count which end of each suit can start first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "fans", "up or down", "foundations both ways"],
    navigation: Navigation::Piles,
});
