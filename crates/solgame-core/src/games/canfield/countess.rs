use std::sync::Arc;

use super::builders::{finish, open_reserves};
use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameId, GameSpec, Redeals, StockPolicy};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("countess", "Countess", None);

pub fn countess() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(canfield());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.stock = Some(StockPolicy {
        draw: 3,
        redeals: Redeals::OneFewerEachPass,
    });
    open_reserves(&mut spec, 4, 3);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    countess,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Four small open reserves, and a stock that comes by threes, by twos and one card at a time.",
            layout: "Four reserves hold three open cards each, one card sets the base rank and four cards start the columns. The other 35 cards are the stock.",
            tip: "Nothing goes into an empty column by itself, so a cleared column is a place to unpack a reserve.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["four reserves", "wrapping", "three passes"],
        navigation: Navigation::Piles,
    },
);
