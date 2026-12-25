use super::variant_builders::single_use_reserves;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("brigade", "Brigade", None);

pub fn brigade() -> Arc<GameSpec> {
    single_use_reserves(
        IDENTITY,
        7,
        13,
        vec![
            DealStep::RankToSuitPiles {
                role: Foundation,
                rank: Rank::Ace,
            },
            DealStep::open(Tableau, vec![5; 7]),
        ],
        ColourRule::Any,
        false,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    brigade,
    CatalogDetails {
        desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 260 }),
        family: Family::Reserves,
        rules: RuleText {
            summary: "Build down on the tableau with a reserve that can only be used once.",
            layout:
                "Seven open columns of five and thirteen single-card reserves. Aces start at home.",
            tip: "Use a reserve card only when it creates a useful destination or goes home.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["one-way reserve", "foundation building"],
    },
);
