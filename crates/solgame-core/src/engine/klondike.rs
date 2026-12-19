//! Klondike expressed as data. Equivalent to the legacy [`crate::Game`] engine.

use std::sync::Arc;

use super::spec::*;
use crate::{DrawProfile, Game, KlondikeLayout, Rank, Suit};

pub const KLONDIKE_DRAW1: &str = "klondike-draw1";
pub const KLONDIKE_DRAW3: &str = "klondike-draw3";
pub const EASTHAVEN: &str = "easthaven";
pub(crate) const EASTHAVEN_OPENING_HEIGHT: u8 = 3;
pub(crate) const EASTHAVEN_ROW_WIDTH: DealRowWidth = DealRowWidth::AllowFinalPartial;
pub const WHITEHEAD: &str = "whitehead";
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
    build(
        GameId::new(id),
        title,
        draw,
        Redeals::Unlimited,
        KlondikeLayout::Classic,
    )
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
    build(id, "Thoughtful", draw, redeals, KlondikeLayout::Thoughtful)
}

pub fn whitehead() -> Arc<GameSpec> {
    build(
        GameId::new(WHITEHEAD),
        "Whitehead",
        1,
        Redeals::Limited(0),
        KlondikeLayout::Whitehead,
    )
}

/// Easthaven (Kings only): no waste, one stock row per draw.
pub fn easthaven() -> Arc<GameSpec> {
    build(
        GameId::new(EASTHAVEN),
        "Easthaven",
        1,
        Redeals::Limited(0),
        KlondikeLayout::Easthaven,
    )
}

impl KlondikeLayout {
    pub(crate) const fn onto(self) -> Link {
        Link {
            rank: RankStep::Descending,
            colour: if self.is_whitehead() {
                ColourRule::Same
            } else {
                ColourRule::Alternating
            },
            suit: SuitRule::Any,
        }
    }

    pub(crate) const fn run(self) -> Link {
        Link {
            suit: if self.is_whitehead() {
                SuitRule::Same
            } else {
                SuitRule::Any
            },
            ..self.onto()
        }
    }

    pub(crate) const fn vacancy(self) -> EmptyAccepts {
        if self.is_whitehead() {
            EmptyAccepts::Any
        } else {
            EmptyAccepts::Rank(Rank::King)
        }
    }
}

fn build(
    id: GameId,
    title: &str,
    draw: u8,
    redeals: Redeals,
    layout: KlondikeLayout,
) -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    )];
    if !layout.is_easthaven() {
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
        max_run: if from == ZoneRole::Tableau {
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
        deal: vec![
            match layout {
                KlondikeLayout::Classic => DealStep::Staircase(ZoneRole::Tableau),
                KlondikeLayout::Thoughtful | KlondikeLayout::Whitehead => {
                    DealStep::OpenStaircase(ZoneRole::Tableau)
                }
                KlondikeLayout::Easthaven => DealStep::Heights {
                    role: ZoneRole::Tableau,
                    heights: vec![EASTHAVEN_OPENING_HEIGHT; Game::COLUMN_COUNT],
                },
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: [
            Some(to_tableau(ZoneRole::Tableau)),
            (!layout.is_easthaven()).then(|| to_tableau(ZoneRole::Waste)),
            (!layout.is_whitehead()).then(|| to_tableau(ZoneRole::Foundation)),
            Some(to_foundation(ZoneRole::Tableau)),
            (!layout.is_easthaven()).then(|| to_foundation(ZoneRole::Waste)),
        ]
        .into_iter()
        .flatten()
        .collect(),
        stock: (!layout.is_easthaven()).then_some(StockPolicy { draw, redeals }),
        deal_row: layout.is_easthaven().then_some(DealRowRule {
            to: ZoneRole::Tableau,
            require_no_empty: false,
            width: EASTHAVEN_ROW_WIDTH,
        }),
        collect: None,
        pair: None,
        flip_exposed: true,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
