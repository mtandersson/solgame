use std::sync::Arc;

use super::builders::finish;
use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameId, GameSpec, Redeals, StockPolicy};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("canfield-rush", "Canfield Rush", None);

pub fn canfield_rush() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(canfield());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.stock = Some(StockPolicy {
        draw: 3,
        redeals: Redeals::OneFewerEachPass,
    });
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    canfield_rush,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::ReserveColumns),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Canfield in three passes: by threes, by twos and one card at a time.",
            layout: "Thirteen cards form the reserve, one card sets the base rank and four cards start the columns. The other 34 cards are the stock.",
            tip: "The last pass shows every card, so remember what lies in the waste and save room in the columns for it.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["reserve", "wrapping", "three passes"],
        navigation: Navigation::Piles,
    },
);
