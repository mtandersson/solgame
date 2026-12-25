use super::builders::{builds, game, homes, piles, ANY};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("castle-of-indolence", "Castle of Indolence", None);

pub fn castle_of_indolence() -> Arc<GameSpec> {
    let mut spec = game(IDENTITY, 2);
    spec.stock = None;
    spec.zones.extend(homes((0..8).map(|x| (x, 0)), false));
    spec.zones
        .extend(piles(Reserve, "reserve", (0..4).map(|x| (x, 1)), None));
    spec.zones
        .extend(piles(Tableau, "tableau", (0..8).map(|x| (x, 2)), None));
    spec.deal = vec![
        DealStep::open(Reserve, vec![13; 4]),
        DealStep::open(Tableau, vec![7, 7, 7, 7, 6, 6, 6, 6]),
    ];
    spec.rules = builds(
        [Tableau, Reserve],
        Tableau,
        ANY.step(RankStep::Descending),
        EmptyAccepts::Any,
    );
    spec.rules.extend(builds(
        [Tableau, Reserve],
        Foundation,
        ANY.step(RankStep::Ascending),
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, castle_of_indolence, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 260 }),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Build down by rank and work through four reserves.",
        layout: "Eight open columns of seven, seven, seven, seven, six, six, six and six cards. Four open reserves hold thirteen cards each.",
        tip: "Play an exposed reserve card to uncover the next one.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundation building", "single cards"],
});
