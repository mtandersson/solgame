use super::builders::{builds, piles, ANY};
use super::waste_heaps::{heaps, UP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("strategerie", "Strategerie", None);

pub fn strategerie() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau, Waste};
    let mut spec = heaps(IDENTITY, 1, 4, UP);
    let beside = (5..9).map(|column| (column, 1));
    spec.zones.extend(piles(Cell, "cell", beside, Some(1)));
    let never = Link {
        rank: RankStep::Never,
        ..ANY
    };
    spec.rules
        .extend(builds([Waste], Cell, never, EmptyAccepts::Any));
    spec.rules
        .extend(builds([Cell], Tableau, ANY, EmptyAccepts::Any));
    spec.rules.extend(builds(
        [Cell],
        Foundation,
        UP,
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, strategerie, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Sir Tommy with four cells for cards that have no good heap yet.",
        layout: "One open card lies beside the stock of 51. Four heaps, four cells and four foundations start empty.",
        tip: "A card in a cell can still go to any heap. A card on a heap can only go home, so fill the cells first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["four heaps", "four cells", "any suit"],
    navigation: Navigation::Piles,
});
