//! Klondike expressed as data. Equivalent to the legacy [`crate::Game`] engine.

use std::sync::Arc;

use super::spec::*;
use crate::{DrawProfile, Rank, Suit};

pub const KLONDIKE_DRAW1: &str = "klondike-draw1";
pub const KLONDIKE_DRAW3: &str = "klondike-draw3";
pub const THOUGHTFUL: &str = "thoughtful";

const ANY_COLOUR_SUIT: Link = Link {
    rank: RankStep::Any,
    colour: ColourRule::Any,
    suit: SuitRule::Any,
};

/// Klondike with `draw` cards turned per stock click (1 or 3) and unlimited redeals.
pub fn klondike(draw: u8) -> Arc<GameSpec> {
    let (id, title) = if draw == 3 {
        (KLONDIKE_DRAW3, "Klondike (draw three)")
    } else {
        (KLONDIKE_DRAW1, "Klondike")
    };
    build(GameId::new(id), title, draw, Redeals::Unlimited, false)
}

/// Thoughtful keeps Klondike's layout and transfers, but opens every tableau
/// card. The default catalog ID is reserved for Draw Three with unlimited redeals.
pub fn thoughtful(draw: DrawProfile, redeals: Redeals) -> Arc<GameSpec> {
    let draw = draw.count() as u8;
    let id = match (draw, redeals) {
        (3, Redeals::Unlimited) => GameId::new(THOUGHTFUL),
        (_, Redeals::Unlimited) => GameId::new(format!("thoughtful-draw{draw}")),
        (_, Redeals::Limited(limit)) => {
            GameId::new(format!("thoughtful-draw{draw}-redeals{limit}"))
        }
    };
    build(id, "Thoughtful", draw, redeals, true)
}

fn build(id: GameId, title: &str, draw: u8, redeals: Redeals, open: bool) -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::FanRight, (1, 0)),
    ];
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
    let build_down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Alternating,
        suit: SuitRule::Any,
    };
    let build_up = Link {
        rank: RankStep::Ascending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let to_tableau = |from| MoveRule {
        from,
        to: ZoneRole::Tableau,
        max_run: if from == ZoneRole::Tableau {
            MaxRun::Unlimited
        } else {
            MaxRun::One
        },
        run: build_down,
        onto: build_down,
        empty: EmptyAccepts::Rank(Rank::King),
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
        deal: vec![
            if open {
                DealStep::OpenStaircase(ZoneRole::Tableau)
            } else {
                DealStep::Staircase(ZoneRole::Tableau)
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![
            to_tableau(ZoneRole::Tableau),
            to_tableau(ZoneRole::Waste),
            to_tableau(ZoneRole::Foundation),
            to_foundation(ZoneRole::Tableau),
            to_foundation(ZoneRole::Waste),
        ],
        stock: Some(StockPolicy { draw, redeals }),
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: true,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
