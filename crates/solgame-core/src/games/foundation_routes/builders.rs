//! Shared destination-specific foundation recipes.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Rank;

pub(crate) fn link(rank: RankStep, suit: SuitRule) -> Link {
    Link {
        rank,
        colour: ColourRule::Any,
        suit,
    }
}

pub(super) fn one(from: ZoneRole, to: ZoneRole, onto: Link) -> MoveRule {
    MoveRule {
        from,
        to,
        max_run: MaxRun::One,
        run: link(RankStep::Any, SuitRule::Any),
        onto,
        empty: EmptyAccepts::Any,
    }
}

pub(super) fn home(n: usize, base: Rank, onto: Link, capacity: u8, grid: (u8, u8)) -> ZoneSpec {
    ZoneSpec::new(
        format!("foundation{}", n + 1),
        ZoneRole::Foundation,
        Layout::Pile,
        grid,
    )
    .capacity(capacity)
    .empty_override(EmptyAccepts::Rank(base))
    .onto_override(onto)
}

pub(super) fn stock_game(identity: BuiltinIdentity, decks: u8, redeals: u8) -> GameSpec {
    GameSpec {
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks,
        run_suits: None,
        zones: vec![
            ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
            ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)),
        ],
        deal: Vec::new(),
        rules: Vec::new(),
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(redeals),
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
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    }
}

pub(super) fn finish(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("valid foundation game");
    Arc::new(spec)
}

pub(super) fn arithmetic(identity: BuiltinIdentity, betsy: bool) -> Arc<GameSpec> {
    let mut spec = stock_game(identity, 1, if betsy { 2 } else { 0 });
    let count = if betsy { 12 } else { 13 };
    let steps = [
        RankAdvance::One,
        RankAdvance::Two,
        RankAdvance::Three,
        RankAdvance::Four,
    ];
    let regular = [Rank::Ace, Rank::Two, Rank::Three, Rank::Four];
    let starting = if betsy {
        [Rank::Two, Rank::Four, Rank::Six, Rank::Eight]
    } else {
        regular
    };
    for (n, (base, step)) in starting.into_iter().zip(steps).enumerate() {
        spec.zones.push(home(
            n,
            base,
            link(RankStep::Advance(step), SuitRule::Any),
            count,
            (n as u8 + 3, u8::from(betsy)),
        ));
    }
    if betsy {
        spec.zones.extend((0..4).map(|i| {
            ZoneSpec::new(
                format!("indicator{}", i + 1),
                ZoneRole::Discard,
                Layout::Pile,
                (i + 3, 0),
            )
            .capacity(1)
        }));
        spec.deal.push(DealStep::RanksToPiles {
            role: ZoneRole::Discard,
            ranks: regular.to_vec(),
        });
        spec.win = WinRule::CountIn {
            role: ZoneRole::Foundation,
            count: 48,
        };
    } else {
        spec.zones[1].capacity = Some(1);
        spec.zones.extend((0..4).map(|i| {
            ZoneSpec::new(
                format!("holding{}", i + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (i + 3, 1),
            )
        }));
        spec.rules.extend([
            one(
                ZoneRole::Waste,
                ZoneRole::Tableau,
                link(RankStep::Any, SuitRule::Any),
            ),
            one(
                ZoneRole::Tableau,
                ZoneRole::Foundation,
                link(RankStep::Never, SuitRule::Any),
            ),
        ]);
    }
    spec.deal.extend([
        DealStep::RanksToPiles {
            role: ZoneRole::Foundation,
            ranks: starting.to_vec(),
        },
        DealStep::OneEach {
            role: ZoneRole::Waste,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ]);
    spec.rules.push(one(
        ZoneRole::Waste,
        ZoneRole::Foundation,
        link(RankStep::Never, SuitRule::Any),
    ));
    finish(spec)
}
