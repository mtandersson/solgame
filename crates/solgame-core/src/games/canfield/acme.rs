use std::sync::Arc;

use super::builders::{build, HomeOpening, Profile};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, Redeals, StockPolicy, SuitRule};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("acme", "Acme", None);
pub const ACME: &str = IDENTITY.key;

pub fn acme() -> Arc<GameSpec> {
    build(
        IDENTITY,
        Profile {
            columns: 4,
            reserve: 13,
            tableau: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            run: MaxRun::One,
            homes: HomeOpening::Dealt(Rank::Ace),
            stock: StockPolicy {
                draw: 1,
                redeals: Redeals::Limited(1),
            },
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, acme, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::ReserveColumns), ..DesktopProfile::DEFAULT },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Build four suited homes from predealt Aces.",
        layout: "Four Aces start the foundations, thirteen cards form the reserve and four cards start the tableau. The other 31 form the stock.",
        tip: "Each empty column refills from the reserve until the supply runs out.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["reserve refill", "draw one", "four foundations"],
    navigation: Navigation::Piles,
});
