use std::sync::Arc;

use super::builders::{finish, open_reserves};
use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameId, GameSpec};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("superior-canfield", "Superior Canfield", None);

pub fn superior_canfield() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(canfield());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    open_reserves(&mut spec, 1, 13);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    superior_canfield,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Canfield with an open reserve, where you fill the empty columns yourself.",
            layout: "Thirteen open cards form the reserve, one card sets the base rank and four cards start the columns. The other 34 cards are the stock.",
            tip: "You can see what the reserve hides. Fill an empty column with the card that frees the next useful one there.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["open reserve", "wrapping", "draw three"],
        navigation: Navigation::Piles,
    },
);
