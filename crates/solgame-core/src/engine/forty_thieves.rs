//! The one-pass, single-card version of Forty Thieves.

use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const FORTY_THIEVES: &str = "forty-thieves";

pub const COPPER_GATE: &str = "copper-gate";

pub fn copper_gate() -> Arc<GameSpec> {
    let mut spec = base();
    spec.id = GameId::new(COPPER_GATE);
    spec.title = "Copper Gate".into();
    for rule in spec
        .rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Tableau)
    {
        rule.onto = Link {
            rank: RankStep::Descending,
            colour: ColourRule::Alternating,
            suit: SuitRule::Any,
        };
        rule.empty = EmptyAccepts::Rank(Rank::King);
        if rule.from == ZoneRole::Tableau {
            rule.run = rule.onto;
            rule.max_run = MaxRun::Unlimited;
        }
    }
    spec.validate().expect("valid Copper Gate rules");
    Arc::new(spec)
}

pub fn forty_thieves() -> Arc<GameSpec> {
    Arc::new(base())
}

fn base() -> GameSpec {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)),
    ];
    for index in 0..8 {
        // Each foundation adopts the suit of its first ace. Duplicate suits
        // live in different zones, never by merging or overriding a pile.
        zones.push(
            ZoneSpec::new(
                format!("foundation{}", index + 1),
                ZoneRole::Foundation,
                Layout::Pile,
                (index + 2, 0),
            )
            .capacity(13),
        );
    }
    for index in 0..10 {
        zones.push(ZoneSpec::new(
            format!("tableau{}", index + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (index, 1),
        ));
    }
    let suited = |rank| Link {
        rank,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let mut rules = Vec::new();
    for from in [ZoneRole::Tableau, ZoneRole::Waste] {
        rules.push(MoveRule {
            from,
            to: ZoneRole::Tableau,
            max_run: MaxRun::One,
            run: suited(RankStep::Any),
            onto: suited(RankStep::Descending),
            empty: EmptyAccepts::Any,
        });
        rules.push(MoveRule {
            from,
            to: ZoneRole::Foundation,
            max_run: MaxRun::One,
            run: suited(RankStep::Any),
            onto: suited(RankStep::Ascending),
            empty: EmptyAccepts::Rank(Rank::Ace),
        });
    }
    let spec = GameSpec {
        id: GameId::new(FORTY_THIEVES),
        title: "Forty Thieves".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 2,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![4; 10],
                face_up_tail: 4,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules,
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: false,
        refill: None,
        reach: None,
        clock: None,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate()
        .expect("built-in Forty Thieves spec is valid");
    spec
}
