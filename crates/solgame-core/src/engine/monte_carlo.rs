use std::sync::Arc;

use super::spec::*;

pub const MONTE_CARLO: &str = "monte-carlo";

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
        id: GameId::new(MONTE_CARLO),
        title: "Monte Carlo".into(),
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
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate()
        .expect("built-in Monte Carlo rules are valid");
    Arc::new(spec)
}

pub const SIMPLE_CARLO: &str = "simple-carlo";

pub fn simple_carlo() -> Arc<GameSpec> {
    let mut game = monte_carlo();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(SIMPLE_CARLO);
    spec.title = "Simple Carlo".into();
    spec.pair.as_mut().expect("Monte Carlo pairs").reach = PairReach::Any;
    spec.compaction
        .as_mut()
        .expect("Monte Carlo compacts")
        .trigger = CompactionTrigger::AfterRemoval;
    spec.validate().expect("valid Simple Carlo");
    game
}
