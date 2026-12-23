use std::sync::Arc;

use super::builders::{build, HomeOpening, Profile, ANY_SUIT_WRAPPING};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun, Redeals, StockPolicy};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kansas", "Kansas", None);

pub fn kansas() -> Arc<GameSpec> {
    build(
        IDENTITY,
        Profile {
            columns: 3,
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
    kansas,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::ReserveColumns),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Rainbow with only three columns.",
            layout: "Thirteen cards form the reserve, one card sets the base rank and three cards start the columns. The other 35 cards are the stock.",
            tip: "With three columns there is little room: look for moves that empty one, so that the reserve gets shorter.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["reserve", "any suit", "draw one", "no redeal"],
        navigation: Navigation::Piles,
    },
);
