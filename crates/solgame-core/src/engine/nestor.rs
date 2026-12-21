use std::sync::Arc;

use super::spec::*;

pub const NESTOR: &str = "nestor";

pub fn nestor() -> Arc<GameSpec> {
    let mut zones = (0..8)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            ZoneRole::Reserve,
            Layout::Pile,
            (i, 0),
        )
        .capacity(1)
    }));
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 0),
    ));
    let spec = GameSpec {
        id: GameId::new(NESTOR),
        title: "Nestor".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::RankDistinctEightBySix {
                role: ZoneRole::Tableau,
            },
            DealStep::OneEach {
                role: ZoneRole::Reserve,
                face_up: true,
            },
        ],
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::EqualRank,
            reach: PairReach::Any,
            single: SingleRemoval::Never,
            from: vec![ZoneRole::Tableau, ZoneRole::Reserve],
            to: ZoneRole::Discard,
        }),
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate().expect("built-in Nestor rules are valid");
    Arc::new(spec)
}

pub const VERTICAL: &str = "vertical";
pub const PATIENT_PAIRS: &str = "patient-pairs";
pub const DOUBLETS: &str = "doublets";

#[derive(Clone, Copy)]
enum Supply {
    None,
    OpenReserves(u8),
    HiddenRefill,
}

pub fn vertical() -> Arc<GameSpec> {
    top_pairs(
        VERTICAL,
        "Vertical",
        &[6, 6, 6, 7, 6, 6, 6],
        7,
        Supply::OpenReserves(9),
    )
}

pub fn patient_pairs() -> Arc<GameSpec> {
    top_pairs(PATIENT_PAIRS, "Patient Pairs", &[4; 13], 4, Supply::None)
}

pub fn doublets() -> Arc<GameSpec> {
    top_pairs(DOUBLETS, "Doublets", &[4; 12], 1, Supply::HiddenRefill)
}

fn top_pairs(id: &str, title: &str, heights: &[u8], exposed: u8, supply: Supply) -> Arc<GameSpec> {
    use ZoneRole::{Discard, Reserve, Stock, Tableau};
    let mut spec = Arc::unwrap_or_clone(nestor());
    spec.id = GameId::new(id);
    spec.title = title.into();
    spec.zones = heights
        .iter()
        .enumerate()
        .map(|(i, _)| {
            ZoneSpec::new(
                format!("tableau{}", i + 1),
                Tableau,
                Layout::FanDown,
                (i as u8, 1),
            )
        })
        .collect();
    spec.deal = vec![DealStep::Heights {
        role: Tableau,
        heights: heights.to_vec(),
        face_up_tail: exposed,
    }];
    let pair = spec.pair.as_mut().expect("equal-rank pairing");
    pair.from = vec![Tableau];
    let discard_column = match supply {
        Supply::None => 0,
        Supply::OpenReserves(count) => {
            spec.zones.extend((0..count).map(|i| {
                ZoneSpec::new(format!("reserve{}", i + 1), Reserve, Layout::Pile, (i, 0))
                    .capacity(1)
            }));
            spec.deal.push(DealStep::OneEach {
                role: Reserve,
                face_up: true,
            });
            pair.from.push(Reserve);
            count
        }
        Supply::HiddenRefill => {
            // A stock role can refill a column without exposing the next
            // source card. No StockPolicy means it cannot be drawn by hand.
            spec.zones
                .push(ZoneSpec::new("hidden-supply", Stock, Layout::Pile, (0, 0)));
            spec.deal.push(DealStep::Rest {
                role: Stock,
                face_up: false,
            });
            spec.refill = Some(RefillRule {
                from: Stock,
                to: Tableau,
                fallback: None,
            });
            spec.flip_exposed = true;
            1
        }
    };
    spec.zones.push(ZoneSpec::new(
        "discard",
        Discard,
        Layout::Pile,
        (discard_column, 0),
    ));
    spec.validate().expect("built-in top-pair profile is valid");
    Arc::new(spec)
}
