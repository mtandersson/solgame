use super::uintah::uintah;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-uintah", "Double Uintah", None);

pub fn double_uintah() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(uintah());
    spec.rename(IDENTITY);
    spec.decks = 2;
    let homes = ZoneSpec::row("foundation", Foundation, Layout::Pile, 4, (7, 0));
    spec.zones.extend(homes.enumerate().map(|(at, mut home)| {
        home.name = format!("foundation{}", at + 5);
        home
    }));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_uintah, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Golf,
    rules: RuleText {
        summary: "Uintah with two decks: four red foundations and four black ones.",
        layout: "Two random cards of each suit start the eight foundations. The other 96 cards are the stock.",
        objective: "Bring all cards onto the eight foundations. Four are red and four are black.",
        moves: &[
            "The top card of the waste goes on a foundation of its colour if it is one rank higher or lower. King and Ace are neighbours.",
            "Cards stay on the foundations.",
        ],
        tip: "Keep the four foundations of a colour on different ranks. Then most cards find a place.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "eight foundations", "draw three", "same colour"],
});
