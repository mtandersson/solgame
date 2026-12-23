use std::sync::Arc;

use super::builders::{build, HomeOpening, Profile, ANY_SUIT_WRAPPING};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun, Redeals, StockPolicy};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rainbow", "Rainbow", None);

pub fn rainbow() -> Arc<GameSpec> {
    build(
        IDENTITY,
        Profile {
            columns: 4,
            reserve: 13,
            tableau: ANY_SUIT_WRAPPING,
            run: MaxRun::Unlimited,
            homes: HomeOpening::Seeded,
            stock: StockPolicy {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    rainbow,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::ReserveColumns),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Canfield where the columns take any suit, with a single walk through the stock.",
            layout: "Thirteen cards form the reserve, one card sets the base rank and four cards start the columns. The other 34 cards are the stock.",
            tip: "The stock comes only once, so place its cards on the columns while you can and keep the runs short enough to take apart.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["reserve", "any suit", "draw one", "no redeal"],
        navigation: Navigation::Piles,
    },
);
