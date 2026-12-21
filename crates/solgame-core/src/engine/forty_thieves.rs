//! Stock and waste games on ten columns, with foundations and optional cells.

use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const FORTY_THIEVES: &str = "forty-thieves";

pub const FORTY_AND_EIGHT: &str = "forty-and-eight";
pub const DEUCES: &str = "deuces";

pub fn deuces() -> Arc<GameSpec> {
    let mut spec = base();
    spec.id = GameId::new(DEUCES);
    spec.title = "Deuces".into();
    for (foundation, suit) in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == ZoneRole::Foundation)
        .zip(Suit::ALL.into_iter().cycle())
    {
        foundation.fixed_suit = Some(suit);
    }
    spec.deal = vec![
        DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Two,
        },
        DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto.rank = RankStep::AscendingWrap;
            rule.empty = EmptyAccepts::Rank(Rank::Two);
        }
    }
    spec.validate().expect("built-in Deuces rules are valid");
    Arc::new(spec)
}

pub fn forty_and_eight() -> Arc<GameSpec> {
    let mut spec = base();
    spec.id = GameId::new(FORTY_AND_EIGHT);
    spec.title = "Forty and Eight".into();
    spec.zones
        .retain(|zone| zone.role != ZoneRole::Tableau || zone.grid.0 < 8);
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![5; 8],
        face_up_tail: 5,
    };
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(1),
    });
    spec.validate()
        .expect("built-in Forty and Eight rules are valid");
    Arc::new(spec)
}

pub const LIMITED: &str = "limited";

pub fn limited() -> Arc<GameSpec> {
    classic_stock_game(
        LIMITED,
        "Limited",
        (12, 3),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::OneWithEmptyBuffers,
        false,
    )
}

pub const LUCAS: &str = "lucas";

pub fn lucas() -> Arc<GameSpec> {
    classic_stock_game(
        LUCAS,
        "Lucas",
        (13, 3),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::Unlimited,
        true,
    )
}

pub const MARIA: &str = "maria";

pub fn maria() -> Arc<GameSpec> {
    classic_stock_game(
        MARIA,
        "Maria",
        (9, 4),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Alternating,
            suit: SuitRule::Any,
        },
        MaxRun::OneWithEmptyBuffers,
        false,
    )
}

pub const NAPOLEONS_SHOULDER: &str = "napoleons-shoulder";

pub fn napoleons_shoulder() -> Arc<GameSpec> {
    let mut game = classic_stock_game(
        NAPOLEONS_SHOULDER,
        "Napoleon's Shoulder",
        (12, 4),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        MaxRun::One,
        false,
    );
    let spec = Arc::make_mut(&mut game);
    for rule in &mut spec.rules {
        if rule.from == ZoneRole::Tableau && rule.to == ZoneRole::Tableau {
            rule.empty = EmptyAccepts::None;
        }
    }
    spec.validate().expect("valid Napoleon's Shoulder rules");
    game
}

pub const BUSY_ACES: &str = "busy-aces";

pub fn busy_aces() -> Arc<GameSpec> {
    classic_stock_game(
        BUSY_ACES,
        "Busy Aces",
        (12, 1),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::One,
        false,
    )
}

pub const FAMOUS_FIFTY: &str = "famous-fifty";

pub fn famous_fifty() -> Arc<GameSpec> {
    classic_stock_game(
        FAMOUS_FIFTY,
        "Famous Fifty",
        (10, 5),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::One,
        false,
    )
}

pub const STREETS: &str = "streets";

pub fn streets() -> Arc<GameSpec> {
    classic_stock_game(
        STREETS,
        "Streets",
        (10, 4),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Alternating,
            suit: SuitRule::Any,
        },
        MaxRun::One,
        false,
    )
}

pub const FLORADORA: &str = "floradora";
pub const NAPOLEONS_SQUARE: &str = "napoleons-square";

pub fn floradora() -> Arc<GameSpec> {
    let mut game = classic_stock_game(
        FLORADORA,
        "Floradora",
        (6, 6),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        MaxRun::One,
        false,
    );
    let spec = Arc::make_mut(&mut game);
    for (i, zone) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == ZoneRole::Foundation)
        .enumerate()
    {
        zone.fixed_suit = Some(Suit::ALL[i % 4]);
        zone.capacity = Some(12);
    }
    for column in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == ZoneRole::Tableau)
    {
        column.grid.0 += 3;
    }
    spec.zones.push(
        ZoneSpec::new("kings", ZoneRole::Foundation, Layout::Pile, (0, 1))
            .capacity(8)
            .empty_override(EmptyAccepts::Rank(Rank::King))
            .onto_override(Link {
                rank: RankStep::Equal,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            }),
    );
    spec.validate().expect("valid Floradora rules");
    game
}

pub fn napoleons_square() -> Arc<GameSpec> {
    let mut game = classic_stock_game(
        NAPOLEONS_SQUARE,
        "Napoleon's Square",
        (12, 4),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::Unlimited,
        false,
    );
    let spec = Arc::make_mut(&mut game);
    for (i, zone) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == ZoneRole::Foundation)
        .enumerate()
    {
        zone.fixed_suit = Some(Suit::ALL[i / 2]);
    }
    spec.validate().expect("valid Napoleon's Square rules");
    game
}

pub const DIPLOMAT: &str = "diplomat";

pub fn diplomat() -> Arc<GameSpec> {
    classic_stock_game(
        DIPLOMAT,
        "Diplomat",
        (8, 4),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        MaxRun::OneWithEmptyBuffers,
        false,
    )
}

fn classic_stock_game(
    id: &str,
    title: &str,
    (columns, height): (u8, u8),
    build: Link,
    runs: MaxRun,
    aces_and_redeal: bool,
) -> Arc<GameSpec> {
    let mut spec = base();
    spec.id = GameId::new(id);
    spec.title = title.into();
    spec.zones.retain(|zone| zone.role != ZoneRole::Tableau);
    spec.zones.extend((0..columns).map(|index| {
        ZoneSpec::new(
            format!("tableau{}", index + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (index, 1),
        )
    }));
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![height; usize::from(columns)],
        face_up_tail: height,
    };
    for rule in spec
        .rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Tableau)
    {
        rule.onto = build;
        if rule.from == ZoneRole::Tableau {
            rule.run = build;
            rule.max_run = runs;
        }
    }
    if aces_and_redeal {
        for (foundation, suit) in spec
            .zones
            .iter_mut()
            .filter(|zone| zone.role == ZoneRole::Foundation)
            .zip(Suit::ALL.into_iter().cycle())
        {
            foundation.fixed_suit = Some(suit);
        }
        spec.deal.insert(
            0,
            DealStep::RankToSuitPiles {
                role: ZoneRole::Foundation,
                rank: Rank::Ace,
            },
        );
        spec.stock = Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(1),
        });
    }
    spec.validate().expect("valid classic two-deck stock game");
    Arc::new(spec)
}

pub const COPPER_GATE: &str = "copper-gate";

pub fn copper_gate() -> Arc<GameSpec> {
    build_table(
        COPPER_GATE,
        "Copper Gate",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [4; 10],
            visible: 4,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const EMPEROR: &str = "emperor";

pub const RANK_AND_FILE: &str = "rank-and-file";
pub const WESTCLIFF: &str = "westcliff";

pub fn emperor() -> Arc<GameSpec> {
    emperor_family(EMPEROR, "Emperor", MaxRun::OneWithEmptyBuffers)
}

pub fn rank_and_file() -> Arc<GameSpec> {
    emperor_family(RANK_AND_FILE, "Rank and File", MaxRun::Unlimited)
}

pub fn westcliff() -> Arc<GameSpec> {
    let mut game = alternating_ten_columns(WESTCLIFF, "Westcliff", MaxRun::Unlimited, 3);
    let spec = Arc::make_mut(&mut game);
    spec.decks = 1;
    spec.zones
        .retain(|zone| zone.role != ZoneRole::Foundation || zone.grid.0 < 6);
    for (zone, suit) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == ZoneRole::Foundation)
        .zip(Suit::ALL)
    {
        zone.fixed_suit = Some(suit);
    }
    spec.validate().expect("built-in Westcliff rules are valid");
    game
}

fn emperor_family(id: &str, title: &str, runs: MaxRun) -> Arc<GameSpec> {
    alternating_ten_columns(id, title, runs, 4)
}

fn alternating_ten_columns(id: &str, title: &str, runs: MaxRun, height: u8) -> Arc<GameSpec> {
    build_table(
        id,
        title,
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            runs,
            empty: EmptyAccepts::Any,
            heights: [height; 10],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

enum Supply {
    Waste { draw: u8, redeals: u8 },
    Rows { fill_gaps_first: bool },
}

struct TableRules {
    cells: u8,
    build: Link,
    runs: MaxRun,
    empty: EmptyAccepts,
    heights: [u8; 10],
    visible: u8,
    supply: Supply,
    reverse: bool,
}

fn build_table(id: &str, title: &str, table: TableRules) -> Arc<GameSpec> {
    let mut spec = base();
    spec.id = GameId::new(id);
    spec.title = title.into();
    spec.flip_exposed = table.heights.iter().any(|&h| h > table.visible);
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: table.heights.to_vec(),
        face_up_tail: table.visible,
    };
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.onto = table.build;
            rule.empty = table.empty;
            if rule.from == ZoneRole::Tableau {
                rule.run = table.build;
                rule.max_run = table.runs;
            }
        } else if table.reverse {
            rule.onto.rank = RankStep::Descending;
            rule.empty = EmptyAccepts::Rank(Rank::King);
        }
    }
    if table.cells > 0 {
        spec.decks = 1;
        // A single deck needs four foundations. Use the other slots for cells.
        spec.zones
            .retain(|z| z.role != ZoneRole::Foundation || z.grid.0 < 6);
        for i in 0..table.cells {
            spec.zones.push(
                ZoneSpec::new(
                    format!("cell{}", i + 1),
                    ZoneRole::Cell,
                    Layout::Pile,
                    (6 + i, 0),
                )
                .capacity(1),
            );
        }
        let exits: Vec<_> = spec
            .rules
            .iter()
            .filter(|rule| rule.from == ZoneRole::Waste)
            .map(|rule| MoveRule {
                from: ZoneRole::Cell,
                ..*rule
            })
            .collect();
        spec.rules.extend(exits);
        for from in [ZoneRole::Tableau, ZoneRole::Waste] {
            spec.rules.push(MoveRule {
                from,
                to: ZoneRole::Cell,
                max_run: MaxRun::One,
                run: table.build,
                onto: table.build,
                empty: EmptyAccepts::Any,
            });
        }
    }
    match table.supply {
        Supply::Waste { draw, redeals } => {
            spec.stock = Some(StockPolicy {
                draw,
                redeals: Redeals::Limited(redeals),
            })
        }
        Supply::Rows { fill_gaps_first } => {
            spec.stock = None;
            spec.zones.retain(|z| z.role != ZoneRole::Waste);
            spec.rules.retain(|rule| rule.from != ZoneRole::Waste);
            spec.deal_row = Some(DealRowRule {
                to: ZoneRole::Tableau,
                require_no_empty: fill_gaps_first,
                width: DealRowWidth::AllowFinalPartial,
            });
        }
    }
    spec.validate().expect("valid ten-column rules");
    Arc::new(spec)
}

pub fn forty_thieves() -> Arc<GameSpec> {
    Arc::new(base())
}

pub const INTERCHANGE: &str = "interchange";
pub const BREAKWATER: &str = "breakwater";
pub const ALTERNATIONS: &str = "alternations";

pub fn interchange() -> Arc<GameSpec> {
    interchange_family(
        INTERCHANGE,
        "Interchange",
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        EmptyAccepts::Rank(Rank::King),
    )
}

pub fn breakwater() -> Arc<GameSpec> {
    interchange_family(
        BREAKWATER,
        "Breakwater",
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        EmptyAccepts::Any,
    )
}

pub fn alternations() -> Arc<GameSpec> {
    interchange_family(
        ALTERNATIONS,
        "Alternations",
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Alternating,
            suit: SuitRule::Any,
        },
        EmptyAccepts::Any,
    )
}

fn interchange_family(id: &str, title: &str, link: Link, empty: EmptyAccepts) -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau};
    let mut spec = base();
    spec.id = GameId::new(id);
    spec.title = title.into();
    spec.zones.retain(|z| z.role != Tableau || z.grid.0 < 7);
    spec.deal = (0..7)
        .map(|row| DealStep::OneEach {
            role: Tableau,
            face_up: row % 2 == 0,
        })
        .chain([DealStep::Rest {
            role: Stock,
            face_up: false,
        }])
        .collect();
    spec.flip_exposed = true;
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Tableau) {
        rule.onto = link;
        rule.empty = empty;
        if rule.from == Tableau {
            rule.run = link;
            rule.max_run = MaxRun::Unlimited;
        }
    }
    spec.validate()
        .expect("built-in alternating-facing profile is valid");
    Arc::new(spec)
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
            // The base tableau rule is used by Forty Thieves, Deuces and
            // Forty and Eight. Derived rule profiles explicitly replace it.
            max_run: if from == ZoneRole::Tableau {
                MaxRun::OneWithEmptyBuffers
            } else {
                MaxRun::One
            },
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
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate()
        .expect("built-in Forty Thieves spec is valid");
    spec
}

pub const SILK_ROAD: &str = "silk-road";
pub fn silk_road() -> Arc<GameSpec> {
    build_table(
        SILK_ROAD,
        "Silk Road",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [4, 4, 4, 4, 4, 4, 4, 4, 4, 4],
            visible: 4,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const SWITCHBACK: &str = "switchback";
pub fn switchback() -> Arc<GameSpec> {
    build_table(
        SWITCHBACK,
        "Switchback",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [2, 3, 4, 5, 6, 6, 5, 4, 3, 2],
            visible: 6,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const MOON_LADDER: &str = "moon-ladder";
pub fn moon_ladder() -> Arc<GameSpec> {
    build_table(
        MOON_LADDER,
        "Moon Ladder",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [5, 4, 3, 2, 2, 3, 4, 5, 6, 6],
            visible: 2,
            supply: Supply::Waste {
                draw: 2,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub const PAINTED_STEPS: &str = "painted-steps";
pub fn painted_steps() -> Arc<GameSpec> {
    build_table(
        PAINTED_STEPS,
        "Painted Steps",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 6, 7, 6, 5, 4],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub const TIDAL_RING: &str = "tidal-ring";
pub fn tidal_ring() -> Arc<GameSpec> {
    build_table(
        TIDAL_RING,
        "Tidal Ring",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [5, 5, 5, 5, 5, 5, 5, 5, 5, 5],
            visible: 5,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const HIGH_MEADOW: &str = "high-meadow";
pub fn high_meadow() -> Arc<GameSpec> {
    build_table(
        HIGH_MEADOW,
        "High Meadow",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [7, 6, 5, 4, 3, 2, 3, 4, 5, 6],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub const HARBOR_LIGHTS: &str = "harbor-lights";
pub fn harbor_lights() -> Arc<GameSpec> {
    build_table(
        HARBOR_LIGHTS,
        "Harbor Lights",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [3, 5, 3, 5, 3, 5, 3, 5, 3, 5],
            visible: 3,
            supply: Supply::Waste {
                draw: 2,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub const SNOW_BRIDGE: &str = "snow-bridge";
pub fn snow_bridge() -> Arc<GameSpec> {
    build_table(
        SNOW_BRIDGE,
        "Snow Bridge",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::None,
            heights: [6, 5, 4, 3, 2, 1, 2, 3, 4, 5],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub const MIRROR_HALL: &str = "mirror-hall";
pub fn mirror_hall() -> Arc<GameSpec> {
    build_table(
        MIRROR_HALL,
        "Mirror Hall",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [6, 6, 6, 4, 4, 4, 4, 6, 6, 6],
            visible: 3,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub const POCKET_PARADE: &str = "pocket-parade";
pub fn pocket_parade() -> Arc<GameSpec> {
    build_table(
        POCKET_PARADE,
        "Pocket Parade",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 2,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [3, 3, 3, 3, 3, 3, 3, 3, 3, 3],
            visible: 3,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const KINGFISHER: &str = "kingfisher";
pub fn kingfisher() -> Arc<GameSpec> {
    build_table(
        KINGFISHER,
        "Kingfisher",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [4, 3, 2, 1, 2, 2, 1, 2, 3, 4],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub const GLASS_ARCADE: &str = "glass-arcade";
pub fn glass_arcade() -> Arc<GameSpec> {
    build_table(
        GLASS_ARCADE,
        "Glass Arcade",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [4, 2, 4, 2, 4, 2, 4, 2, 4, 2],
            visible: 4,
            supply: Supply::Waste {
                draw: 2,
                redeals: 1,
            },
            reverse: false,
        },
    )
}

pub const LANTERN_WALK: &str = "lantern-walk";
pub fn lantern_walk() -> Arc<GameSpec> {
    build_table(
        LANTERN_WALK,
        "Lantern Walk",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 5, 4, 3, 2, 1],
            visible: 1,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: false,
        },
    )
}

pub const THREE_KEYS: &str = "three-keys";
pub fn three_keys() -> Arc<GameSpec> {
    build_table(
        THREE_KEYS,
        "Three Keys",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 3,
            runs: MaxRun::One,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [5, 4, 3, 2, 1, 2, 3, 4, 5, 4],
            visible: 2,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const SILVER_SPIRE: &str = "silver-spire";
pub fn silver_spire() -> Arc<GameSpec> {
    build_table(
        SILVER_SPIRE,
        "Silver Spire",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 2,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 1, 2, 2, 3, 3, 4, 4, 5, 5],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub const CROWN_RELAY: &str = "crown-relay";
pub fn crown_relay() -> Arc<GameSpec> {
    build_table(
        CROWN_RELAY,
        "Crown Relay",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [5, 4, 3, 2, 1, 2, 3, 4, 5, 6],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 0,
            },
            reverse: true,
        },
    )
}

pub const REDWOOD_TRAIL: &str = "redwood-trail";
pub fn redwood_trail() -> Arc<GameSpec> {
    build_table(
        REDWOOD_TRAIL,
        "Redwood Trail",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 3,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [2, 2, 2, 4, 4, 4, 4, 2, 2, 2],
            visible: 1,
            supply: Supply::Waste {
                draw: 2,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub const NORTH_WIND: &str = "north-wind";
pub fn north_wind() -> Arc<GameSpec> {
    build_table(
        NORTH_WIND,
        "North Wind",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [6, 5, 4, 3, 2, 1, 1, 2, 3, 4],
            visible: 3,
            supply: Supply::Waste {
                draw: 2,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub const AMBER_LOCK: &str = "amber-lock";
pub fn amber_lock() -> Arc<GameSpec> {
    build_table(
        AMBER_LOCK,
        "Amber Lock",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [4, 1, 4, 1, 4, 1, 4, 1, 4, 1],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 1,
            },
            reverse: false,
        },
    )
}

pub const RAINFALL: &str = "rainfall";
pub fn rainfall() -> Arc<GameSpec> {
    build_table(
        RAINFALL,
        "Rainfall",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [2, 2, 2, 2, 2, 2, 2, 2, 2, 2],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub const SUNRISE_RIDGE: &str = "sunrise-ridge";
pub fn sunrise_ridge() -> Arc<GameSpec> {
    build_table(
        SUNRISE_RIDGE,
        "Sunrise Ridge",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 3,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 5, 4, 3, 2, 1],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: true,
        },
    )
}

pub const CROSSCURRENT: &str = "crosscurrent";
pub fn crosscurrent() -> Arc<GameSpec> {
    build_table(
        CROSSCURRENT,
        "Crosscurrent",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [3, 1, 2, 4, 3, 1, 2, 4, 3, 1],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub const STONE_ORCHARD: &str = "stone-orchard";
pub fn stone_orchard() -> Arc<GameSpec> {
    build_table(
        STONE_ORCHARD,
        "Stone Orchard",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [3, 3, 3, 3, 3, 3, 3, 3, 3, 3],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub const KINGS_FERRY: &str = "kings-ferry";
pub fn kings_ferry() -> Arc<GameSpec> {
    build_table(
        KINGS_FERRY,
        "Kings Ferry",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [4, 3, 2, 1, 1, 2, 1, 2, 3, 4],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: true,
        },
    )
}

pub const SPIRAL_COURT: &str = "spiral-court";
pub fn spiral_court() -> Arc<GameSpec> {
    build_table(
        SPIRAL_COURT,
        "Spiral Court",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 3,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [2, 2, 2, 3, 3, 3, 3, 2, 2, 2],
            visible: 3,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: false,
        },
    )
}

pub const SLATE_QUARRY: &str = "slate-quarry";
pub fn slate_quarry() -> Arc<GameSpec> {
    build_table(
        SLATE_QUARRY,
        "Slate Quarry",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 4,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [4, 4, 4, 4, 2, 2, 4, 4, 4, 4],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub const RIVER_JUNCTION: &str = "river-junction";
pub fn river_junction() -> Arc<GameSpec> {
    build_table(
        RIVER_JUNCTION,
        "River Junction",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 1, 2, 2, 3, 3, 2, 2, 1, 1],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: true,
        },
    )
}

pub const DAWN_CHORUS: &str = "dawn-chorus";
pub fn dawn_chorus() -> Arc<GameSpec> {
    build_table(
        DAWN_CHORUS,
        "Dawn Chorus",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 3,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [2, 3, 2, 3, 2, 3, 2, 3, 2, 3],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: true,
        },
    )
}

pub const AUTUMN_LOOP: &str = "autumn-loop";
pub fn autumn_loop() -> Arc<GameSpec> {
    build_table(
        AUTUMN_LOOP,
        "Autumn Loop",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [3, 4, 5, 4, 3, 3, 4, 5, 4, 3],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: false,
        },
    )
}

fn refill_table(source: ZoneRole, id: &str, title: &str, table: TableRules) -> Arc<GameSpec> {
    let mut spec = build_table(id, title, table);
    Arc::make_mut(&mut spec).refill = Some(RefillRule {
        from: source,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    spec.validate().expect("valid automatic refill");
    spec
}

pub const SPRING_WELL: &str = "spring-well";
pub fn spring_well() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        SPRING_WELL,
        "Spring Well",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 4, 3, 2, 1, 2, 3],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const ROYAL_FOUNTAIN: &str = "royal-fountain";
pub fn royal_fountain() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        ROYAL_FOUNTAIN,
        "Royal Fountain",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 3,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [4, 3, 2, 1, 1, 2, 3, 4, 5, 4],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub const ARCHIPELAGO: &str = "archipelago";
pub fn archipelago() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        ARCHIPELAGO,
        "Archipelago",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 4,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 5, 1, 5, 1, 5, 1, 5, 1, 5],
            visible: 1,
            supply: Supply::Waste {
                draw: 2,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub const ECHO_CHAMBER: &str = "echo-chamber";
pub fn echo_chamber() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        ECHO_CHAMBER,
        "Echo Chamber",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::One,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [5, 4, 3, 2, 1, 1, 2, 3, 4, 5],
            visible: 5,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const GARDEN_MAZE: &str = "garden-maze";
pub fn garden_maze() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        GARDEN_MAZE,
        "Garden Maze",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::None,
            heights: [3, 3, 1, 1, 3, 3, 1, 1, 3, 3],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 0,
            },
            reverse: true,
        },
    )
}

pub const HIDDEN_BROOK: &str = "hidden-brook";
pub fn hidden_brook() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        HIDDEN_BROOK,
        "Hidden Brook",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 4, 3, 4, 3, 2, 1],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const SUN_VAULT: &str = "sun-vault";
pub fn sun_vault() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        SUN_VAULT,
        "Sun Vault",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [1, 4, 2, 3, 1, 4, 2, 3, 1, 4],
            visible: 2,
            supply: Supply::Waste {
                draw: 2,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub const TWIN_FALLS: &str = "twin-falls";
pub fn twin_falls() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        TWIN_FALLS,
        "Twin Falls",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 4, 3, 2, 1, 2],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: false,
        },
    )
}

pub const TURNING_MILL: &str = "turning-mill";
pub fn turning_mill() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        TURNING_MILL,
        "Turning Mill",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [3, 2, 1, 2, 3, 4, 5, 4, 3, 2],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub const EVENING_STAR: &str = "evening-star";
pub fn evening_star() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        EVENING_STAR,
        "Evening Star",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 3,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 3, 2, 1, 4, 3, 2],
            visible: 2,
            supply: Supply::Waste {
                draw: 2,
                redeals: 0,
            },
            reverse: true,
        },
    )
}

pub const EIGHT_SAGES: &str = "eight-sages";

pub fn eight_sages() -> Arc<GameSpec> {
    let mut game = classic_stock_game(
        EIGHT_SAGES,
        "Eight Sages",
        (8, 1),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Alternating,
            suit: SuitRule::Any,
        },
        MaxRun::One,
        false,
    );
    let spec = Arc::make_mut(&mut game);
    spec.rules
        .retain(|rule| rule.from != ZoneRole::Tableau || rule.to != ZoneRole::Tableau);
    spec.deal.insert(
        1,
        DealStep::OneEach {
            role: ZoneRole::Waste,
            face_up: true,
        },
    );
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(1),
    });
    spec.validate().expect("valid Eight Sages rules");
    game
}

pub const GYPSY: &str = "gypsy";
pub const YEAST_DOUGH: &str = "yeast-dough";
pub const NOMAD: &str = "nomad";

pub fn gypsy() -> Arc<GameSpec> {
    packed_stock_rows(GYPSY, "Gypsy", 3, 1, false)
}

pub fn yeast_dough() -> Arc<GameSpec> {
    packed_stock_rows(YEAST_DOUGH, "Yeast Dough", 3, 3, false)
}

pub fn nomad() -> Arc<GameSpec> {
    packed_stock_rows(NOMAD, "Nomad", 4, 4, true)
}

fn packed_stock_rows(id: &str, title: &str, height: u8, open: u8, cell: bool) -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Stock, Tableau};
    let descending = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Alternating,
        suit: SuitRule::Any,
    };
    let ascending = Link {
        rank: RankStep::Ascending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let mut game = classic_stock_game(id, title, (8, height), descending, MaxRun::Unlimited, false);
    let spec = Arc::make_mut(&mut game);
    spec.stock = None;
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
    });
    spec.flip_exposed = true;
    spec.zones.retain(|zone| zone.role != ZoneRole::Waste);
    spec.rules.retain(|rule| rule.from != ZoneRole::Waste);
    for (i, zone) in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == Foundation)
        .enumerate()
    {
        zone.fixed_suit = Some(Suit::ALL[i / 2]);
    }
    spec.deal = vec![
        DealStep::Heights {
            role: Tableau,
            heights: vec![height; 8],
            face_up_tail: open,
        },
        DealStep::Rest {
            role: Stock,
            face_up: false,
        },
    ];
    let single = |from, to, onto, empty| MoveRule {
        from,
        to,
        max_run: MaxRun::One,
        run: descending,
        onto,
        empty,
    };
    spec.rules.extend([
        single(Foundation, Tableau, descending, EmptyAccepts::Any),
        single(
            Foundation,
            Foundation,
            ascending,
            EmptyAccepts::Rank(Rank::Ace),
        ),
    ]);
    if cell {
        let any = Link {
            rank: RankStep::Any,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        };
        spec.zones
            .push(ZoneSpec::new("cell", Cell, Layout::Pile, (1, 0)).capacity(1));
        spec.rules.extend([
            single(Foundation, Cell, any, EmptyAccepts::Any),
            single(Tableau, Cell, any, EmptyAccepts::Any),
            single(Cell, Tableau, descending, EmptyAccepts::Any),
            single(Cell, Foundation, ascending, EmptyAccepts::Rank(Rank::Ace)),
        ]);
    }
    spec.validate().expect("valid packed stock row game");
    game
}

pub const INDIAN: &str = "indian";

pub fn indian() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau, Waste};
    let layout = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Different,
    };
    let mut game = classic_stock_game(INDIAN, "Indian", (10, 3), layout, MaxRun::One, false);
    let spec = Arc::make_mut(&mut game);
    spec.flip_exposed = true;
    spec.deal = vec![
        DealStep::Heights {
            role: Tableau,
            heights: vec![3; 10],
            face_up_tail: 2,
        },
        DealStep::OneEach {
            role: Waste,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    for (i, home) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == Foundation)
        .enumerate()
    {
        home.fixed_suit = Some(Suit::ALL[i / 2]);
    }
    let takebacks = [Tableau, Foundation].map(|to| {
        let template = spec
            .rules
            .iter()
            .find(|r| r.from == Tableau && r.to == to)
            .expect("stock family route");
        MoveRule {
            from: Foundation,
            ..*template
        }
    });
    spec.rules.extend(takebacks);
    spec.validate().expect("valid Indian");
    game
}

pub const EIGHT_TIMES_EIGHT: &str = "eight-times-eight";
pub const SINGLE_RAIL: &str = "single-rail";

pub fn eight_times_eight() -> Arc<GameSpec> {
    open_stock_runs(
        EIGHT_TIMES_EIGHT,
        "8 × 8",
        (8, 8),
        2,
        ColourRule::Alternating,
        Redeals::Unlimited,
    )
}

pub fn single_rail() -> Arc<GameSpec> {
    let mut game = open_stock_runs(
        SINGLE_RAIL,
        "Single Rail",
        (4, 1),
        1,
        ColourRule::Any,
        Redeals::Limited(0),
    );
    let spec = Arc::make_mut(&mut game);
    use ZoneRole::{Foundation, Tableau, Waste};
    spec.deal.insert(
        1,
        DealStep::OneEach {
            role: Waste,
            face_up: true,
        },
    );
    let takeback = spec
        .rules
        .iter()
        .find(|r| r.from == Tableau && r.to == Tableau)
        .expect("stock family tableau rule");
    spec.rules.push(MoveRule {
        from: Foundation,
        max_run: MaxRun::One,
        ..*takeback
    });
    spec.validate().expect("valid Single Rail");
    game
}

fn open_stock_runs(
    id: &str,
    title: &str,
    opening: (u8, u8),
    decks: u8,
    colour: ColourRule,
    redeals: Redeals,
) -> Arc<GameSpec> {
    use ZoneRole::Foundation;
    let descending = Link {
        rank: RankStep::Descending,
        colour,
        suit: SuitRule::Any,
    };
    let mut game = classic_stock_game(id, title, opening, descending, MaxRun::Unlimited, false);
    let spec = Arc::make_mut(&mut game);
    spec.decks = decks;
    spec.stock = Some(StockPolicy { draw: 1, redeals });
    spec.zones
        .retain(|z| z.role != Foundation || z.grid.0 < 2 + 4 * decks);
    for (i, home) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == Foundation)
        .enumerate()
    {
        home.fixed_suit = Some(Suit::ALL[i / usize::from(decks)]);
    }
    spec.validate().expect("valid open stock run game");
    game
}
