use super::grid_builders::grid;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("weddings", "Weddings", None);

pub fn weddings() -> Arc<GameSpec> {
    let mut spec = grid(
        IDENTITY,
        25,
        5,
        PairMatch::EqualRank,
        PairReach::Neighbors { diagonal: true },
        SingleRemoval::Never,
    );
    spec.compaction = Some(CompactionRule {
        to: ZoneRole::Tableau,
        trigger: CompactionTrigger::ManualFill,
        order: CompactionOrder::Upwards { columns: 5 },
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, weddings, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::FiveByFive),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Monte Carlo in which the cards move straight up to close the gaps.",
        layout: "Twenty-five open cards lie in five rows of five. The other 27 cards are the stock.",
        stock: "Press the stock when you want to close the gaps. The cards slide straight up in their columns, and the stock fills the empty places below them.",
        tip: "Cards stay in their column for the whole game. Bring two of a rank together by clearing below one of them and above the other.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["equal ranks", "grid", "pairs", "fill"],
    navigation: Navigation::Piles,
});
