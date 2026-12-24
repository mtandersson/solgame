use super::grid_builders::group_grid;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fifteens", "Fifteens", None);
pub const FIFTEENS: &str = IDENTITY.key;

pub fn fifteens() -> Arc<GameSpec> {
    group_grid(
        IDENTITY,
        16,
        4,
        GroupRule {
            total: 15,
            highest_numeric: Rank::Nine,
            numeric_min: 2,
            numeric_max: 9,
            with_court: false,
            special: SpecialGroup::SameRankFour(Rank::Ten),
            one_suit: false,
        },
        SingleRemoval::Never,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    fifteens,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Pyramid,
        rules: RuleText {
            summary:
                "Remove number-card groups adding to fifteen or a quartet of equal high cards.",
            layout: "Sixteen open cards start in a four-by-four grid, with thirty-six in stock.",
            tip: "Spare the small cards when you can. They complete the most groups.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["group selection", "arithmetic", "automatic refill"],
        navigation: Navigation::Piles,
    },
);
