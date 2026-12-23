use std::sync::Arc;

use super::builders::{build, HomeOpening, Profile};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun, Redeals, StockPolicy};
use crate::games::klondike::table::SAME_SUIT;
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("coyote", "Coyote", None);

pub fn coyote() -> Arc<GameSpec> {
    build(
        IDENTITY,
        Profile {
            columns: 4,
            reserve: 13,
            tableau: SAME_SUIT,
            run: MaxRun::Unlimited,
            homes: HomeOpening::Dealt(Rank::Ace),
            stock: StockPolicy {
                draw: 1,
                redeals: Redeals::Limited(1),
            },
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    coyote,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::ReserveColumns),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Acme where whole runs may move.",
            layout: "The four Aces start the foundations. Thirteen cards form the reserve, four cards start the columns and the other 31 are the stock.",
            tip: "Move a run onto a higher card of its suit whenever you can: each column that you empty takes a card from the reserve.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["reserve", "same suit", "draw one", "one redeal"],
        navigation: Navigation::Piles,
    },
);
