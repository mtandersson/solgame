//! One-card foundation games with distinct destination build links.
use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const CALCULATION: &str = "calculation";
pub const BETSY_ROSS: &str = "betsy-ross";
pub const ACES_AND_KINGS: &str = "aces-and-kings";
pub const ODD_AND_EVEN: &str = "odd-and-even";
pub const INTERREGNUM: &str = "interregnum";

fn link(rank: RankStep, suit: SuitRule) -> Link {
    Link {
        rank,
        colour: ColourRule::Any,
        suit,
    }
}

fn one(from: ZoneRole, to: ZoneRole, onto: Link) -> MoveRule {
    MoveRule {
        from,
        to,
        max_run: MaxRun::One,
        run: link(RankStep::Any, SuitRule::Any),
        onto,
        empty: EmptyAccepts::Any,
    }
}

fn home(n: usize, base: Rank, onto: Link, capacity: u8, grid: (u8, u8)) -> ZoneSpec {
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

fn stock_game(id: &str, title: &str, decks: u8, redeals: u8) -> GameSpec {
    GameSpec {
        id: GameId::new(id),
        title: title.into(),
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
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    }
}

fn finish(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("valid foundation game");
    Arc::new(spec)
}

fn arithmetic(betsy: bool) -> Arc<GameSpec> {
    let (id, title) = if betsy {
        (BETSY_ROSS, "Betsy Ross")
    } else {
        (CALCULATION, "Calculation")
    };
    let mut spec = stock_game(id, title, 1, if betsy { 2 } else { 0 });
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

pub fn calculation() -> Arc<GameSpec> {
    arithmetic(false)
}

pub fn betsy_ross() -> Arc<GameSpec> {
    arithmetic(true)
}

pub fn aces_and_kings() -> Arc<GameSpec> {
    let mut spec = stock_game(ACES_AND_KINGS, "Aces and Kings", 2, 0);
    spec.zones[0].grid = (2, 2);
    spec.zones[1].grid = (3, 2);
    spec.zones.extend((0..8).map(|i| {
        let (base, rank) = if i < 4 {
            (Rank::Ace, RankStep::Ascending)
        } else {
            (Rank::King, RankStep::Descending)
        };
        home(i, base, link(rank, SuitRule::Any), 13, (i as u8, 0))
    }));
    spec.zones.extend((0..2).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            ZoneRole::Reserve,
            Layout::FanDown,
            (7 * i, 1),
        )
        .capacity(13)
    }));
    spec.zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i + 2, 1),
        )
        .capacity(1)
    }));
    spec.deal = vec![
        DealStep::Heights {
            role: ZoneRole::Reserve,
            heights: vec![13; 2],
            face_up_tail: 13,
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
    ];
    for from in [
        ZoneRole::Waste,
        ZoneRole::Reserve,
        ZoneRole::Tableau,
        ZoneRole::Foundation,
    ] {
        spec.rules.push(one(
            from,
            ZoneRole::Foundation,
            link(RankStep::Never, SuitRule::Any),
        ));
        // Until the stock is empty every single-card slot is occupied. No rule
        // places anything on an occupied slot; when open, any top card may fill it.
        spec.rules.push(one(
            from,
            ZoneRole::Tableau,
            link(RankStep::Never, SuitRule::Any),
        ));
    }
    spec.refill = Some(RefillRule {
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    finish(spec)
}

pub fn odd_and_even() -> Arc<GameSpec> {
    let mut spec = stock_game(ODD_AND_EVEN, "Odd and Even", 2, 1);
    spec.zones[0].grid = (0, 1);
    spec.zones[1].grid = (1, 1);
    for (n, suit) in Suit::ALL.into_iter().cycle().take(8).enumerate() {
        let base = if n < 4 { Rank::Ace } else { Rank::Two };
        spec.zones.push(
            home(
                n,
                base,
                link(RankStep::Advance(RankAdvance::Two), SuitRule::Same),
                13,
                (n as u8 + 1, 0),
            )
            .fixed_suit(suit),
        );
    }
    spec.zones.extend((0..9).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            ZoneRole::Reserve,
            Layout::Pile,
            (3 + i % 3, i / 3 + 1),
        )
        .capacity(1)
    }));
    spec.deal = vec![
        DealStep::OneEach {
            role: ZoneRole::Reserve,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    spec.rules.extend([
        one(
            ZoneRole::Reserve,
            ZoneRole::Foundation,
            link(RankStep::Never, SuitRule::Any),
        ),
        one(
            ZoneRole::Waste,
            ZoneRole::Foundation,
            link(RankStep::Never, SuitRule::Any),
        ),
        one(
            ZoneRole::Waste,
            ZoneRole::Reserve,
            link(RankStep::Never, SuitRule::Any),
        ),
    ]);
    spec.refill = Some(RefillRule {
        from: ZoneRole::Waste,
        to: ZoneRole::Reserve,
        fallback: Some(ZoneRole::Stock),
    });
    finish(spec)
}

pub fn interregnum() -> Arc<GameSpec> {
    let mut spec = stock_game(INTERREGNUM, "Interregnum", 2, 0);
    spec.stock = None;
    spec.zones.truncate(1);
    spec.zones[0].grid = (0, 2);
    spec.zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("indicator{}", i + 1),
            ZoneRole::Reserve,
            Layout::Pile,
            (i + 1, 0),
        )
        .capacity(1)
    }));
    for (i, indicator) in spec.zones_of(ZoneRole::Reserve).into_iter().enumerate() {
        spec.zones.push(
            ZoneSpec::new(
                format!("foundation{}", i + 1),
                ZoneRole::Foundation,
                Layout::Pile,
                (i as u8 + 1, 1),
            )
            .capacity(13)
            .foundation_indicator(indicator),
        );
    }
    spec.zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i + 1, 2),
        )
    }));
    spec.deal = vec![
        DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        },
        DealStep::OneEach {
            role: ZoneRole::Reserve,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    spec.deal_row = Some(DealRowRule {
        to: ZoneRole::Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
    });
    let wrap = link(RankStep::AscendingWrap, SuitRule::Any);
    spec.rules = [ZoneRole::Tableau, ZoneRole::Reserve]
        .into_iter()
        .map(|from| one(from, ZoneRole::Foundation, wrap))
        .collect();
    finish(spec)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Card;

    #[test]
    fn arithmetic_steps_wrap_at_king_without_losing_suit_constraints() {
        let c = |rank, suit| Card { rank, suit };
        for (step, lower, upper) in [
            (RankAdvance::One, Rank::King, Rank::Ace),
            (RankAdvance::Two, Rank::Queen, Rank::Ace),
            (RankAdvance::Two, Rank::King, Rank::Two),
            (RankAdvance::Three, Rank::Queen, Rank::Two),
            (RankAdvance::Four, Rank::Queen, Rank::Three),
        ] {
            let rule = link(RankStep::Advance(step), SuitRule::Any);
            assert!(rule.holds(c(upper, Suit::Hearts), c(lower, Suit::Spades)));
            assert!(!rule.holds(c(lower, Suit::Hearts), c(upper, Suit::Spades)));
        }
        let suited = link(RankStep::Advance(RankAdvance::Two), SuitRule::Same);
        assert!(suited.holds(c(Rank::Two, Suit::Hearts), c(Rank::King, Suit::Hearts)));
        assert!(!suited.holds(c(Rank::Two, Suit::Hearts), c(Rank::King, Suit::Spades)));
    }
}
