use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const SIR_TOMMY: &str = "sir-tommy";

pub fn sir_tommy() -> Arc<GameSpec> {
    let mut zones = (0..4)
        .map(|column| {
            ZoneSpec::new(
                format!("parking{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile, 0),
        )
        .capacity(13)
    }));
    zones.push(ZoneSpec::new("feed", ZoneRole::Reserve, Layout::Pile, (0, 0)).capacity(1));
    zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));

    let unrestricted = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let mut rules = vec![MoveRule {
        from: ZoneRole::Reserve,
        to: ZoneRole::Tableau,
        max_run: MaxRun::One,
        run: unrestricted,
        onto: unrestricted,
        empty: EmptyAccepts::Any,
    }];
    rules.extend([ZoneRole::Reserve, ZoneRole::Tableau].map(|from| MoveRule {
        from,
        to: ZoneRole::Foundation,
        max_run: MaxRun::One,
        run: unrestricted,
        onto: Link {
            rank: RankStep::Ascending,
            ..unrestricted
        },
        empty: EmptyAccepts::Rank(Rank::Ace),
    }));
    let spec = GameSpec {
        id: GameId::new(SIR_TOMMY),
        title: "Sir Tommy".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Reserve,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules,
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: Some(RefillRule {
            from: ZoneRole::Stock,
            to: ZoneRole::Reserve,
            fallback: None,
        }),
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in Sir Tommy rules are valid");
    Arc::new(spec)
}
