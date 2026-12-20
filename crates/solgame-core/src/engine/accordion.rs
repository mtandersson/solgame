//! Accordion: all fifty-two cards in a row; a pile moves onto a neighbour one or
//! three places to its left when rank or suit matches, and the row closes up.

use std::sync::Arc;

use super::spec::*;

pub const ACCORDION: &str = "accordion";

pub fn accordion() -> Arc<GameSpec> {
    let zones = (0..52u8)
        .map(|i| {
            ZoneSpec::new(
                format!("pile{}", i + 1),
                ZoneRole::Tableau,
                Layout::Pile,
                (i, 0),
            )
        })
        .collect();
    let matches = Link {
        rank: RankStep::SameRankOrSuit,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let spec = GameSpec {
        id: GameId::new(ACCORDION),
        title: "Accordion".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        }],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::WholePile,
            run: matches,
            onto: matches,
            empty: EmptyAccepts::None,
        }],
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: false,
        compaction: None,
        refill: None,
        reach: Some(Reach {
            role: ZoneRole::Tableau,
            offsets: vec![1, 3],
        }),
        clock: None,
        win: WinRule::OnePile(ZoneRole::Tableau),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
