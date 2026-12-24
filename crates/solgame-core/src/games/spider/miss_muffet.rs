use super::sorting::matching;
use super::table::KINGS_ONLY;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("miss-muffet", "Miss Muffet", None);

pub fn miss_muffet() -> Arc<GameSpec> {
    let columns = [vec![(6, 6)], vec![(5, 5); 8], vec![(6, 6)]].concat();
    matching(IDENTITY, columns, KINGS_ONLY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    miss_muffet,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Spider,
        rules: RuleText {
            summary: "Curds and Whey on ten deeper columns.",
            layout:
                "Ten open columns: six cards in the first and the last, five in each of the others.",
            tip: "With only ten columns a gap is rare. Keep a King ready for it.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["open tableau", "same suit or rank", "sorted columns"],
        navigation: Navigation::Piles,
    },
);
