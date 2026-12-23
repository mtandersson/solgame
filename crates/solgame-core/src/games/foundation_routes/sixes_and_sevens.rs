use std::sync::Arc;

use super::two_way::{at_most, columns, finished, kind, onto_columns, table, Supply, GAPS_ONLY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("sixes-and-sevens", "Sixes and Sevens", None);

pub fn sixes_and_sevens() -> Arc<GameSpec> {
    use ZoneRole::{Tableau, Waste};
    let mut spec = table(
        IDENTITY,
        2,
        Supply::Waste(0),
        [
            kind(2, Rank::Six, RankStep::Descending, 6),
            kind(2, Rank::Seven, RankStep::Ascending, 7),
        ],
    );
    columns(&mut spec, 9, 9, 1, 1);
    at_most(&mut spec, 1);
    for source in [Tableau, Waste] {
        spec.rules
            .push(onto_columns(source, GAPS_ONLY, EmptyAccepts::Any));
    }
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sixes_and_sevens, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Foundations go down from the Sixes and up from the Sevens, with nine places for cards that wait.",
        layout: "All Sixes and Sevens start on sixteen foundations. Nine columns hold one open card each, and the other 79 cards are the stock.",
        tip: "Do not fill an empty column at once. Wait for a card that can go home soon, such as a Five or an Eight.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up and down", "single pass"],
    navigation: Navigation::Piles,
});
