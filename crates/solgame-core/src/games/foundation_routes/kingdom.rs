use std::sync::Arc;

use super::two_way::{finished, kind, singles, table, whatever_the_suits, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kingdom", "Kingdom", None);

pub fn kingdom() -> Arc<GameSpec> {
    let kinds = [kind(2, Rank::Ace, RankStep::Ascending, 13).empty()];
    let mut spec = table(IDENTITY, 2, Supply::Waste(0), kinds);
    whatever_the_suits(&mut spec, &[Rank::Ace]);
    singles(&mut spec, 8, 8);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kingdom, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Eight open cards, eight foundations in any suit, and a single pass.",
        layout: "An Ace starts the first foundation, and the other seven are empty. Eight columns hold one open card each. The other 95 cards are the stock.",
        tip: "Spread the foundations out over many ranks, so that most cards fit somewhere.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "any suit", "single pass"],
    navigation: Navigation::Piles,
});
