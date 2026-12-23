use std::sync::Arc;

use super::builders::{build, HomeOpening, Profile};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Link, MaxRun, RankStep, Redeals, StockPolicy};
use crate::games::klondike::table::SAME_SUIT;
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("storehouse", "Storehouse", None);

pub fn storehouse() -> Arc<GameSpec> {
    build(
        IDENTITY,
        Profile {
            columns: 4,
            reserve: 13,
            tableau: Link {
                rank: RankStep::DescendingWrap,
                ..SAME_SUIT
            },
            run: MaxRun::Unlimited,
            homes: HomeOpening::Dealt(Rank::Two),
            stock: StockPolicy {
                draw: 1,
                redeals: Redeals::Limited(2),
            },
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    storehouse,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::ReserveColumns),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Build in suit from the four Twos, with the Aces last.",
            layout: "The four Twos start the foundations. Thirteen cards form the reserve, four cards start the columns and the other 31 are the stock.",
            tip: "Make every move you see until the reserve is gone. After that, choose with care what goes into an empty column.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["reserve", "same suit", "draw one", "two redeals"],
        navigation: Navigation::Piles,
    },
);
