use std::sync::Arc;

use super::builders::{build, HomeOpening, Profile};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, Redeals, StockPolicy, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("chameleon", "Chameleon", None);
pub const CHAMELEON: &str = IDENTITY.key;

pub fn chameleon() -> Arc<GameSpec> {
    build(
        IDENTITY,
        Profile {
            columns: 3,
            reserve: 12,
            tableau: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            run: MaxRun::Unlimited,
            homes: HomeOpening::Seeded,
            stock: StockPolicy {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chameleon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::ReserveColumns), ..DesktopProfile::DEFAULT },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Build suited homes from a dealt base while linking tableau cards by rank alone.",
        layout: "Twelve cards form the reserve, three cards start the tableau and one card sets the common base rank. The other 36 form the stock.",
        tip: "Each empty column refills from the reserve until the supply runs out.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["reserve refill", "draw one", "four foundations"],
    navigation: Navigation::Piles,
});
