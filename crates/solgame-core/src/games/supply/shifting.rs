use super::builders::{builds, ANY};
use super::waste_heaps::{heaps, UP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("shifting", "Shifting", None);

pub fn shifting() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = heaps(IDENTITY, 1, 4, UP);
    let down = Link {
        rank: RankStep::Descending,
        ..ANY
    };
    spec.rules.extend(builds(
        [Tableau],
        Tableau,
        down,
        EmptyAccepts::Rank(Rank::King),
    ));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, shifting, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Sir Tommy where cards can move from heap to heap.",
        layout: "One open card lies beside the stock of 51. Four heaps and four foundations start empty.",
        moves: &[
            "Put the open card beside the stock on any heap, or on a foundation.",
            "The last card of a heap goes to a foundation, or on a card one rank higher on another heap, whatever the suits.",
            "From another heap, an empty heap takes only a King. The open card beside the stock may go there whatever it is.",
        ],
        tip: "A run down to a low card comes apart by itself. Look for a move between the heaps before you place the next card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["four heaps", "moves between heaps", "any suit"],
    navigation: Navigation::Piles,
});
