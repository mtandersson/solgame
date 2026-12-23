use std::sync::Arc;

use super::builders::link;
use super::two_way::{
    at_most, columns, filled_from, finished, kind, reserves, table, Supply, BY_TWO,
};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, SuitRule, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("even-and-odd", "Even and Odd", None);

pub fn even_and_odd() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Waste};
    let mut spec = table(
        IDENTITY,
        1,
        Supply::Waste(0),
        [
            kind(1, Rank::Ace, BY_TWO, 7).empty(),
            kind(1, Rank::Two, BY_TWO, 6).empty(),
        ],
    );
    for home in spec.zones.iter_mut().filter(|zone| zone.role == Foundation) {
        home.fixed_suit = None;
        home.onto_override = Some(link(BY_TWO, SuitRule::Any));
    }
    reserves(&mut spec, 3, 6, 1);
    columns(&mut spec, 9, 9, 1, 1);
    at_most(&mut spec, 1);
    spec.refill = filled_from(Waste, Some(Stock));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, even_and_odd, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Boulevard with one deck, where suits do not matter.",
        layout: "Three reserves hold six cards each, and only the top one is open. Nine columns hold one open card each. The other 25 cards are the stock, and the foundations start empty.",
        tip: "When equal cards are open, play the one from a reserve first. It turns up a hidden card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one deck", "rank steps", "any suit"],
    navigation: Navigation::Piles,
});
