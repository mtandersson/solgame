//! Shared stock/tableau recipes; individual declarations select their parameters.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{Rank, Suit};

pub(super) fn emperor_family(identity: BuiltinIdentity, runs: MaxRun) -> Arc<GameSpec> {
    alternating_ten_columns(identity, runs, 4)
}

pub(super) fn alternating_ten_columns(
    identity: BuiltinIdentity,
    runs: MaxRun,
    height: u8,
) -> Arc<GameSpec> {
    build_table(
        identity.key,
        identity.title,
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

pub(crate) enum Supply {
    Waste { draw: u8, redeals: u8 },
    Rows { fill_gaps_first: bool },
}

pub(crate) struct TableRules {
    pub(crate) cells: u8,
    pub(crate) build: Link,
    pub(crate) runs: MaxRun,
    pub(crate) empty: EmptyAccepts,
    pub(crate) heights: [u8; 10],
    pub(crate) visible: u8,
    pub(crate) supply: Supply,
    pub(crate) reverse: bool,
}

pub(crate) fn build_table(id: &str, title: &str, table: TableRules) -> Arc<GameSpec> {
    let mut spec = base(id, title);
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
                per_pile: 1,
                redeals: 0,
            });
        }
    }
    spec.validate().expect("valid ten-column rules");
    Arc::new(spec)
}

pub(super) fn base(id: &str, title: &str) -> GameSpec {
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
        id: GameId::new(id),
        title: title.into(),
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
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate()
        .expect("built-in Forty Thieves spec is valid");
    spec
}

pub(crate) fn classic_stock_game(
    identity: BuiltinIdentity,
    (columns, height): (u8, u8),
    build: Link,
    runs: MaxRun,
    aces_and_redeal: bool,
) -> Arc<GameSpec> {
    let mut spec = base(identity.key, identity.title);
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

pub(super) fn interchange_family(
    identity: BuiltinIdentity,
    link: Link,
    empty: EmptyAccepts,
) -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau};
    let mut spec = base(identity.key, identity.title);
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

pub(super) fn open_stock_runs(
    identity: BuiltinIdentity,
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
    let mut game = classic_stock_game(identity, opening, descending, MaxRun::Unlimited, false);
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

pub(super) fn packed_stock_rows(
    identity: BuiltinIdentity,
    height: u8,
    open: u8,
    cell: bool,
) -> Arc<GameSpec> {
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
    let mut game = classic_stock_game(identity, (8, height), descending, MaxRun::Unlimited, false);
    let spec = Arc::make_mut(&mut game);
    spec.stock = None;
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
        per_pile: 1,
        redeals: 0,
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

pub(super) fn refill_table(
    source: ZoneRole,
    identity: BuiltinIdentity,
    table: TableRules,
) -> Arc<GameSpec> {
    let mut spec = build_table(identity.key, identity.title, table);
    Arc::make_mut(&mut spec).refill = Some(RefillRule {
        count: 1,
        from: source,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    spec.validate().expect("valid automatic refill");
    spec
}
