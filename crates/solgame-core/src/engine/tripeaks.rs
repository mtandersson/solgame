//! Non-wrapping TriPeaks as data: Golf's adjacency play over three overlapping peaks.
//!
//! The ten bottom-row cards are `Tableau` zones (face up); the 18 cards above them are
//! `Pyramid` zones (face down) that turn up once the cards covering them are gone.

use std::sync::Arc;

use super::spec::*;

pub const TRIPEAKS_NON_WRAPPING: &str = "tripeaks-non-wrapping";

pub fn tripeaks() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (2, 0)),
    ];
    // Rows 1..=4 hold 3, 6, 9 and 10 cards. Columns are in half-card units.
    const ROWS: [u16; 4] = [3, 6, 9, 10];
    let first = zones.len() as u16;
    let start = |row: usize| first + ROWS[..row].iter().sum::<u16>();
    for (row, &count) in ROWS.iter().enumerate() {
        for i in 0..count {
            // Each card sits over the two cards of the next row that it overlaps.
            let covers = if row < 3 {
                let below = match row {
                    0 => 2 * i,
                    1 => 3 * (i / 2) + i % 2,
                    _ => i,
                };
                vec![
                    ZoneId(start(row + 1) + below),
                    ZoneId(start(row + 1) + below + 1),
                ]
            } else {
                vec![]
            };
            let col = match row {
                0 => 6 * i + 3,
                1 => 6 * (i / 2) + 2 * (i % 2) + 2,
                2 => 2 * i + 1,
                _ => 2 * i,
            };
            let role = if row == 3 {
                ZoneRole::Tableau
            } else {
                ZoneRole::Pyramid
            };
            zones.push(
                ZoneSpec::new(
                    format!("peak{}-{}", row + 1, i + 1),
                    role,
                    Layout::Pile,
                    (col as u8, row as u8 + 1),
                )
                .capacity(1)
                .blocked_by(covers),
            );
        }
    }
    let adjacent = Link {
        rank: RankStep::Adjacent,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let to_waste = |from| MoveRule {
        from,
        to: ZoneRole::Waste,
        max_run: MaxRun::One,
        run: Link {
            rank: RankStep::Any,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        onto: adjacent,
        empty: EmptyAccepts::None,
    };
    let spec = GameSpec {
        id: GameId::new(TRIPEAKS_NON_WRAPPING),
        title: "TriPeaks".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Pyramid,
                face_up: false,
            },
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::OneEach {
                role: ZoneRole::Waste,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![to_waste(ZoneRole::Tableau), to_waste(ZoneRole::Pyramid)],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: true,
        win: WinRule::ZonesEmpty(ZoneRole::Pyramid),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
