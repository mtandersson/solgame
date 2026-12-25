use super::builders::{build, HomeOpening, Profile};
use crate::games::klondike::table::SAME_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("storehouse", "Storehouse", None);

pub fn storehouse() -> Arc<GameSpec> {
    build(
        IDENTITY,
        Profile {
            columns: 4,
            reserve: 13,
            tableau: SAME_SUIT.step(RankStep::DescendingWrap),
            run: MaxRun::Unlimited,
            homes: HomeOpening::Dealt(Rank::Two),
            stock: StockPolicy::new(1, Redeals::Limited(2)),
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    storehouse,
    CatalogDetails {
        desktop: DesktopProfile::grid(Grid::ReserveColumns),
        family: Family::Canfield,
        rules: RuleText {
            summary: "Build in suit from the four Twos, with the Aces last.",
            layout: "The four Twos start the foundations. Thirteen cards form the reserve, four cards start the columns and the other 31 are the stock.",
            tip: "Make every move you see until the reserve is gone. After that, choose with care what goes into an empty column.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["reserve", "same suit", "draw one", "two redeals"],
    },
);
