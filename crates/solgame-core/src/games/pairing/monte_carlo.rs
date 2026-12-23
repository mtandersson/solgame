use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    CompactionRule, CompactionTrigger, DealStep, GameId, GameSpec, Layout, PairMatch, PairReach,
    PairRule, SingleRemoval, WinRule, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("monte-carlo", "Monte Carlo", None);
pub const MONTE_CARLO: &str = IDENTITY.key;

pub fn monte_carlo() -> Arc<GameSpec> {
    let mut zones = (0..25)
        .map(|i| {
            ZoneSpec::new(
                format!("grid{}", i + 1),
                ZoneRole::Tableau,
                Layout::Pile,
                (i % 5, i / 5),
            )
            .capacity(1)
        })
        .collect::<Vec<_>>();
    zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 1),
    ));
    let spec = GameSpec {
        id: GameId::new(IDENTITY.key),
        title: IDENTITY.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::EqualRank,
            reach: PairReach::Neighbors { diagonal: true },
            single: SingleRemoval::Never,
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        compaction: Some(CompactionRule {
            to: ZoneRole::Tableau,
            trigger: CompactionTrigger::ManualFill,
        }),
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate()
        .expect("built-in Monte Carlo rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, monte_carlo, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::FiveByFive),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Pair neighboring cards of equal rank, and choose when to close the gaps.",
        layout: "The grid starts with twenty-five open cards across five rows, with twenty-seven more in stock.",
        stock: "Use Fill (the stock slot or D) to slide cards into the first gaps in reading order, then deal new cards at the end. You can consolidate even after the stock runs out.",
        tip: "Filling early can create a different set of neighbors. Look at the gaps before clearing them.",
        objective: "Discard all 52 cards in matching pairs.",
        moves: &[
            "Select or drag together two equal ranks touching side-to-side, above and below, or across a corner.",
            "The last card in a row does not touch the first card of the next row.",
            "You may Fill while a pair still exists, but not if filling would leave the board unchanged.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["equal ranks", "grid", "pairs", "fill"],
    navigation: Navigation::Piles,
});
