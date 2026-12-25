use super::builders::{aces_home, builds, game, homes, piles, suited, supply, ANY};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("carpet", "Carpet", None);
pub const CARPET: &str = IDENTITY.key;

pub fn carpet() -> Arc<GameSpec> {
    let mut spec = game(IDENTITY, 1);
    spec.zones = supply((0, 0), (0, 1));
    spec.zones
        .extend(homes([(1, 1), (7, 1), (1, 2), (7, 2)], true));
    spec.zones.extend(piles(
        Reserve,
        "carpet",
        (0..4).flat_map(|row| (2..7).map(move |col| (col, row))),
        Some(1),
    ));
    spec.deal = vec![
        aces_home(true),
        DealStep::one_each(Reserve),
        DealStep::one_each(Waste),
        DealStep::REST,
    ];
    spec.rules = builds(
        [Reserve, Waste],
        Foundation,
        suited(RankStep::Ascending),
        EmptyAccepts::Rank(Rank::Ace),
    );
    spec.rules.extend(builds(
        [Waste],
        Reserve,
        ANY.step(RankStep::Never),
        EmptyAccepts::Any,
    ));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, carpet, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 110 }),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Use twenty single-card pockets to uncover cards for the foundations.",
        layout: "Four Aces start at home, twenty open cards make a four-by-five carpet, and the waste starts with one card.",
        tip: "A hole stays open until you choose to repair it with the waste card.",
        moves: &[
            "Play a reserve card or the waste top to its suited foundation.",
            "Put the waste top in any empty reserve position. There is no building, no reserve-to-reserve move and no automatic refill.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["reserve grid", "single cards", "manual refill"],
});
