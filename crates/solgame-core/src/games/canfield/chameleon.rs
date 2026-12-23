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
        stock: "Draw one card at a time; there is no redeal.",
        tip: "Each empty column refills from the reserve until the supply runs out.",
        objective: "Build four suited foundations upward from the base rank, wrapping from King to Ace.",
        moves: &[
            "Build down regardless of suit and colour, wrapping from Ace to King. Valid runs may move together.",
            "Only the top of the reserve or waste can be moved. Foundation cards stay where they are.",
            "After the reserve runs out, a valid move can fill an empty column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["reserve refill", "draw one", "four foundations"],
    navigation: Navigation::Piles,
});
