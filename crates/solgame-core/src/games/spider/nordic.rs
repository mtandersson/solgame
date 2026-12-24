use super::sorting::matching;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("nordic", "Nordic", None);

pub fn nordic() -> Arc<GameSpec> {
    let columns = [vec![(6, 6)], vec![(5, 5); 8], vec![(6, 6)]].concat();
    matching(IDENTITY, columns, EmptyAccepts::Any)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    nordic,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Spider,
        rules: RuleText {
            summary: "Miss Muffet with gaps that take any card.",
            layout:
                "Ten open columns: six cards in the first and the last, five in each of the others.",
            tip: "Use a gap to split a stack of equal cards into the suits they belong to.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &[
            "open tableau",
            "same suit or rank",
            "any card in gaps",
            "sorted columns",
        ],
        navigation: Navigation::Piles,
    },
);
