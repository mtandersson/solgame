use super::grid_builders::grid;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("quatorze", "Quatorze", None);

pub fn quatorze() -> Arc<GameSpec> {
    let mut spec = grid(
        IDENTITY,
        25,
        5,
        PairMatch::Sum(14),
        PairReach::RowOrColumn,
        SingleRemoval::Never,
    );
    spec.compaction = Some(CompactionRule {
        to: ZoneRole::Tableau,
        trigger: CompactionTrigger::AfterRemoval,
        order: CompactionOrder::GapsFirst,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quatorze, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::FiveByFive),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Pair cards that add up to 14 along the rows and columns of a square.",
        layout: "Twenty-five open cards lie in five rows of five. The other 27 cards are the stock.",
        stock: "Cards from the stock fill the gaps after each pair. Once the stock is empty, the cards left slide forward in reading order.",
        tip: "Once the stock is empty the cards close up after every pair. Work out where they will land before you take one.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 14", "grid", "pairs"],
    navigation: Navigation::Piles,
});
