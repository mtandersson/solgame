use std::sync::Arc;

use super::builders::{build, HomeOpening, Profile};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, Redeals, StockPolicy, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("canfield", "Canfield", None);
pub const CANFIELD: &str = IDENTITY.key;

pub fn canfield() -> Arc<GameSpec> {
    build(
        IDENTITY,
        Profile {
            columns: 4,
            reserve: 13,
            tableau: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            run: MaxRun::Unlimited,
            homes: HomeOpening::Seeded,
            stock: StockPolicy {
                draw: 3,
                redeals: Redeals::Unlimited,
            },
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, canfield, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::ReserveColumns),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Build four foundations from a random base rank, fed by a 13-card reserve.",
        layout: "Thirteen cards form the reserve, one card starts the first foundation and sets the base rank for all four, and four cards start the tableau. The other 34 cards form the stock.",
        tip: "Empty the reserve early: an empty tableau column refills from it automatically.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["reserve", "wrapping", "draw three", "redeals"],
    navigation: Navigation::Piles,
}).also_called(&["Demon"]);
