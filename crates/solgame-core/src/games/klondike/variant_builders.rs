//! Two-deck staircase, suited sequence, and reserve-building variants.

use std::sync::Arc;

use super::builders::{allow_takeback, single_pass, tableau_rules, validated, ANY_COLOUR_SUIT};
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Rank;

pub(super) fn two_deck_staircase(
    identity: BuiltinIdentity,
    columns: u8,
    tableau_empty: EmptyAccepts,
) -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::FanRight, (1, 0)),
    ];
    zones.extend((0..8).map(|pile| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile + 2, 0),
        )
        .capacity(13)
    }));
    zones.extend((0..columns).map(|column| {
        ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column, 1),
        )
    }));

    let alternating_down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Alternating,
        suit: SuitRule::Any,
    };
    let ascending_suit = Link {
        rank: RankStep::Ascending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let rules = [
        (ZoneRole::Tableau, MaxRun::Unlimited),
        (ZoneRole::Waste, MaxRun::One),
    ]
    .into_iter()
    .flat_map(|(from, max_run)| {
        [
            MoveRule {
                from,
                to: ZoneRole::Tableau,
                max_run,
                run: alternating_down,
                onto: alternating_down,
                empty: tableau_empty,
            },
            MoveRule {
                from,
                to: ZoneRole::Foundation,
                max_run: MaxRun::One,
                run: alternating_down,
                onto: ascending_suit,
                empty: EmptyAccepts::Rank(Rank::Ace),
            },
        ]
    })
    .collect();
    let mut spec = GameSpec {
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 2,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::Staircase(ZoneRole::Tableau),
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules,
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(1),
        }),
        deal_row: None,
        collect: None,
        pair: None,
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
        flip_exposed: true,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    allow_takeback(&mut spec);
    validated(spec)
}

pub(super) fn suited_staircase(
    mut game: Arc<GameSpec>,
    identity: BuiltinIdentity,
) -> Arc<GameSpec> {
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(identity.key);
    spec.title = identity.title.into();
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Unlimited,
    });
    let link = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    for rule in spec
        .rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Tableau)
    {
        rule.run = link;
        rule.onto = link;
    }
    spec.validate().expect("valid suited staircase");
    game
}

pub(super) fn single_use_reserves(
    identity: BuiltinIdentity,
    columns: u8,
    reserves: u8,
    mut deal: Vec<DealStep>,
    colour: ColourRule,
    packed: bool,
) -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve};
    let mut spec = tableau_reserve_base(identity, columns, colour, packed);
    for (i, z) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == Foundation)
        .enumerate()
    {
        let start = if reserves > 9 && !packed { 5 } else { 0 };
        z.grid = (start + i as u8, 1);
    }
    let reserve_width = if packed { 8 } else { 9 };
    spec.zones.extend((0..reserves).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            Reserve,
            Layout::Pile,
            (i % reserve_width, i / reserve_width),
        )
        .capacity(1)
    }));
    deal.push(DealStep::OneEach {
        role: Reserve,
        face_up: true,
    });
    spec.deal = deal;
    validated(spec)
}

pub(super) fn single_reserve_stack(
    identity: BuiltinIdentity,
    writable_capacity: Option<u8>,
) -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau};
    let mut spec = tableau_reserve_base(identity, 9, ColourRule::Alternating, false);
    for (i, zone) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == Foundation)
        .enumerate()
    {
        zone.grid = (i as u8 + 5, 0);
    }
    spec.zones.push(
        ZoneSpec::new("reserve", Reserve, Layout::FanDown, (0, 0))
            .capacity(writable_capacity.unwrap_or(8)),
    );
    if writable_capacity.is_some() {
        spec.rules
            .extend([Tableau, Foundation].map(|from| MoveRule {
                from,
                to: Reserve,
                max_run: MaxRun::One,
                run: ANY_COLOUR_SUIT,
                onto: ANY_COLOUR_SUIT,
                empty: EmptyAccepts::Any,
            }));
    }
    spec.deal = vec![
        DealStep::BatchEach {
            role: Reserve,
            count: 8,
            face_up: true,
        },
        DealStep::Heights {
            role: Tableau,
            heights: vec![8, 8, 4, 2, 0, 2, 4, 8, 8],
            face_up_tail: 8,
        },
    ];
    validated(spec)
}

fn tableau_reserve_base(
    identity: BuiltinIdentity,
    columns: u8,
    colour: ColourRule,
    packed: bool,
) -> GameSpec {
    use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};
    let mut spec = single_pass(identity.key, identity.title);
    spec.zones
        .retain(|z| !matches!(z.role, Stock | Waste | Tableau));
    spec.stock = None;
    spec.rules.retain(|rule| rule.from != Waste);
    spec.flip_exposed = true;
    spec.zones.extend((0..columns).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            Tableau,
            Layout::FanDown,
            (i, 2),
        )
    }));
    for rule in tableau_rules(&mut spec) {
        rule.empty = EmptyAccepts::Any;
        if !packed {
            rule.max_run = MaxRun::One;
        }
        rule.onto.colour = colour;
        rule.run.colour = colour;
    }
    let reserve_routes = [Tableau, Foundation].map(|to| {
        let rule = spec
            .rules
            .iter()
            .find(|r| r.from == Tableau && r.to == to)
            .expect("Klondike route");
        MoveRule {
            from: Reserve,
            max_run: MaxRun::One,
            ..*rule
        }
    });
    spec.rules.extend(reserve_routes);
    spec
}
