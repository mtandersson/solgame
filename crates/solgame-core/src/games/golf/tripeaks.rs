//! Non-wrapping TriPeaks as data: Golf's adjacency play over three overlapping peaks.
//!
//! The ten bottom-row cards are `Tableau` zones (face up); the 18 cards above them are
//! `Pyramid` zones (face down) that turn up once the cards covering them are gone.

use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    Redeals, StockPolicy, SuitRule, WinRule, ZoneId, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("tripeaks-non-wrapping", "TriPeaks", None);
pub const TRIPEAKS_NON_WRAPPING: &str = IDENTITY.key;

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
        id: GameId::new(IDENTITY.key),
        title: IDENTITY.title.into(),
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
        gather: None,
        flip_exposed: true,
        win: WinRule::ZonesEmpty(ZoneRole::Pyramid),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tripeaks, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Peaks),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Clear three overlapping peaks by playing cards one rank from the waste.",
        layout: "Twenty-eight cards form three overlapping peaks. Only the ten cards of the bottom row start face up. The other 23 cards form the stock, and one of them starts the waste.",
        stock: "Draw one card to the waste whenever you choose. Neither the stock nor the waste cycles.",
        tip: "Look for a long chain of adjacent ranks that clears a card shared by two peaks.",
        objective: "Clear all three peaks.",
        moves: &[
            "Move a face-up peak card onto the waste if it is exactly one rank higher or lower.",
            "Suits do not matter. Ace and King cannot follow each other.",
            "A card turns up once both cards covering it are gone.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["adjacent ranks", "single pass", "no wrapping", "peaks"],
    navigation: Navigation::ExposedCards,
}).also_called(&["Three Peaks", "Tri Towers", "Triple Peaks"]);
