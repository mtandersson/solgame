//! Shared Klondike layout and tableau recipes, including noncatalog stock profiles.

use std::sync::Arc;

use crate::engine::klondike::EASTHAVEN_ROW_WIDTH;
use crate::engine::*;
use crate::{KlondikeLayout, Rank, Suit};

pub(crate) const ANY_COLOUR_SUIT: Link = Link {
    rank: RankStep::Any,
    colour: ColourRule::Any,
    suit: SuitRule::Any,
};

pub(crate) fn build(
    id: GameId,
    title: &str,
    draw: u8,
    redeals: Redeals,
    layout: KlondikeLayout,
) -> Arc<GameSpec> {
    let mut zones = Vec::new();
    if layout.has_stock() {
        zones.push(ZoneSpec::new(
            "stock",
            ZoneRole::Stock,
            Layout::Pile,
            (0, 0),
        ));
    }
    if layout.has_waste() {
        zones.push(ZoneSpec::new(
            "waste",
            ZoneRole::Waste,
            Layout::FanRight,
            (1, 0),
        ));
    }
    for (i, suit) in Suit::ALL.into_iter().enumerate() {
        zones.push(
            ZoneSpec::new(
                format!("foundation{}", i + 1),
                ZoneRole::Foundation,
                Layout::Pile,
                (3 + i as u8, 0),
            )
            .fixed_suit(suit),
        );
    }
    for i in 0..7u8 {
        zones.push(ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i, 1),
        ));
    }
    let build_up = Link {
        rank: RankStep::Ascending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let to_tableau = |from| MoveRule {
        from,
        to: ZoneRole::Tableau,
        max_run: if from == ZoneRole::Tableau && layout.is_whitehead() {
            MaxRun::UnlimitedWithEmptyBuffers
        } else if from == ZoneRole::Tableau {
            MaxRun::Unlimited
        } else {
            MaxRun::One
        },
        run: layout.run(),
        onto: layout.onto(),
        empty: layout.vacancy(),
    };
    let to_foundation = |from| MoveRule {
        from,
        to: ZoneRole::Foundation,
        max_run: MaxRun::One,
        run: ANY_COLOUR_SUIT,
        onto: build_up,
        empty: EmptyAccepts::Rank(Rank::Ace),
    };
    let spec = GameSpec {
        id,
        title: title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: [
            Some(match layout {
                KlondikeLayout::Classic => DealStep::Staircase(ZoneRole::Tableau),
                KlondikeLayout::Thoughtful | KlondikeLayout::Whitehead => {
                    DealStep::OpenStaircase(ZoneRole::Tableau)
                }
                KlondikeLayout::Easthaven | KlondikeLayout::Yukon | KlondikeLayout::Russian => {
                    DealStep::Heights {
                        role: ZoneRole::Tableau,
                        heights: (0..7).map(|column| layout.opening_height(column)).collect(),
                        face_up_tail: layout.opening_face_up_tail(),
                    }
                }
            }),
            layout.has_stock().then_some(DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            }),
        ]
        .into_iter()
        .flatten()
        .collect(),
        rules: [
            Some(to_tableau(ZoneRole::Tableau)),
            layout.has_waste().then(|| to_tableau(ZoneRole::Waste)),
            Some(to_tableau(ZoneRole::Foundation)),
            Some(to_foundation(ZoneRole::Tableau)),
            layout.has_waste().then(|| to_foundation(ZoneRole::Waste)),
        ]
        .into_iter()
        .flatten()
        .collect(),
        stock: layout.has_waste().then_some(StockPolicy { draw, redeals }),
        deal_row: layout.is_easthaven().then_some(DealRowRule {
            to: ZoneRole::Tableau,
            require_no_empty: false,
            width: EASTHAVEN_ROW_WIDTH,
            per_pile: 1,
            redeals: 0,
        }),
        collect: None,
        pair: None,
        flip_exposed: true,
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
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub(crate) fn single_pass(id: &str, title: &str) -> GameSpec {
    Arc::unwrap_or_clone(build(
        GameId::new(id),
        title,
        1,
        Redeals::Limited(0),
        KlondikeLayout::Classic,
    ))
}

pub(super) fn short_columns(id: &str, title: &str, columns: usize, recycles: u8) -> Arc<GameSpec> {
    let mut spec = single_pass(id, title);
    if columns == 6 {
        keep_six_columns(&mut spec);
    }
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(recycles),
    });
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![3; columns],
        face_up_tail: 1,
    };
    for rule in tableau_rules(&mut spec) {
        rule.empty = EmptyAccepts::Any;
    }
    validated(spec)
}

pub(crate) fn tableau_rules(spec: &mut GameSpec) -> impl Iterator<Item = &mut MoveRule> {
    spec.rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Tableau)
}

/// Lets the top card of a foundation return to a column, one card at a time and
/// where the building rules of the columns accept it.
pub(super) fn allow_takeback(spec: &mut GameSpec) {
    let build = *spec
        .rules
        .iter()
        .find(|rule| (rule.from, rule.to) == (ZoneRole::Tableau, ZoneRole::Tableau))
        .expect("columns are built");
    spec.rules.push(MoveRule {
        from: ZoneRole::Foundation,
        max_run: MaxRun::One,
        ..build
    });
}

pub(super) fn keep_six_columns(spec: &mut GameSpec) {
    let removed = spec
        .zones
        .pop()
        .expect("classic layout has seven tableau zones");
    debug_assert_eq!(removed.role, ZoneRole::Tableau);
}

pub(crate) fn validated(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
