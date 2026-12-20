//! Klondike expressed as data. Equivalent to the legacy [`crate::Game`] engine.

use std::sync::Arc;

use super::spec::*;
use crate::{DrawProfile, Game, KlondikeLayout, Rank, Suit};

pub const KLONDIKE_DRAW1: &str = "klondike-draw1";
pub const KLONDIKE_DRAW3: &str = "klondike-draw3";
pub const VEGAS_DRAW1: &str = "klondike-vegas-draw1";
pub const VEGAS_DRAW3: &str = "klondike-vegas-draw3";
pub const EASTHAVEN: &str = "easthaven";
pub(crate) const EASTHAVEN_OPENING_HEIGHT: u8 = 3;
pub(crate) const EASTHAVEN_ROW_WIDTH: DealRowWidth = DealRowWidth::AllowFinalPartial;
pub const YUKON: &str = "yukon";
const YUKON_OPENING_UP: u8 = 5;
pub const RUSSIAN: &str = "russian";
pub const ALASKA: &str = "alaska";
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

/// Classic Klondike layout with Vegas stock limits: one initial pass and
/// either zero (Draw One) or two (Draw Three) recycles.
pub fn vegas(draw: DrawProfile) -> Arc<GameSpec> {
    let (id, title, recycle_limit) = match draw {
        DrawProfile::One => (VEGAS_DRAW1, "Klondike Vegas (draw one)", 0),
        DrawProfile::Three => (VEGAS_DRAW3, "Klondike Vegas (draw three)", 2),
    };
    build(
        GameId::new(id),
        title,
        draw.count() as u8,
        Redeals::Limited(recycle_limit),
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

/// Yukon has neither a stock nor a waste; any fully exposed suffix can travel.
pub fn yukon() -> Arc<GameSpec> {
    build(
        GameId::new(YUKON),
        "Yukon",
        1,
        Redeals::Limited(0),
        KlondikeLayout::Yukon,
    )
}

/// Russian Solitaire shares the Yukon layout, with same-suit destinations.
pub fn russian() -> Arc<GameSpec> {
    build(
        GameId::new(RUSSIAN),
        "Russian Solitaire",
        1,
        Redeals::Limited(0),
        KlondikeLayout::Russian,
    )
}

/// Alaska uses the Yukon opening with bidirectional same-suit building.
pub fn alaska() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(russian());
    spec.id = GameId::new(ALASKA);
    spec.title = "Alaska".into();
    spec.rules.retain(|rule| rule.from != ZoneRole::Foundation);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.onto.rank = RankStep::Adjacent;
        }
    }
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

impl KlondikeLayout {
    pub(crate) const fn opening_height(self, column: u8) -> u8 {
        match self {
            Self::Easthaven => EASTHAVEN_OPENING_HEIGHT,
            Self::Yukon | Self::Russian if column > 0 => column + YUKON_OPENING_UP,
            _ => column + 1,
        }
    }

    pub(crate) const fn opening_face_up_tail(self) -> u8 {
        match self {
            Self::Yukon | Self::Russian => YUKON_OPENING_UP,
            Self::Whitehead | Self::Thoughtful => u8::MAX,
            _ => 1,
        }
    }

    pub(crate) const fn has_waste(self) -> bool {
        !self.is_easthaven() && !self.is_yukon_family()
    }

    pub(crate) const fn onto(self) -> Link {
        Link {
            rank: RankStep::Descending,
            colour: match self {
                Self::Russian => ColourRule::Any,
                Self::Whitehead => ColourRule::Same,
                _ => ColourRule::Alternating,
            },
            suit: if matches!(self, Self::Russian) {
                SuitRule::Same
            } else {
                SuitRule::Any
            },
        }
    }

    pub(crate) const fn run(self) -> Link {
        if self.is_yukon_family() {
            // The generic and native validators still require every card to be face up.
            return ANY_COLOUR_SUIT;
        }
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
        deal: [
            Some(match layout {
                KlondikeLayout::Classic => DealStep::Staircase(ZoneRole::Tableau),
                KlondikeLayout::Thoughtful | KlondikeLayout::Whitehead => {
                    DealStep::OpenStaircase(ZoneRole::Tableau)
                }
                KlondikeLayout::Easthaven | KlondikeLayout::Yukon | KlondikeLayout::Russian => {
                    DealStep::Heights {
                        role: ZoneRole::Tableau,
                        heights: (0..Game::COLUMN_COUNT as u8)
                            .map(|column| layout.opening_height(column))
                            .collect(),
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
            (!layout.is_whitehead()).then(|| to_tableau(ZoneRole::Foundation)),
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
        }),
        collect: None,
        pair: None,
        flip_exposed: true,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
