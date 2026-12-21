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
pub const THUMB_AND_POUCH: &str = "thumb-and-pouch";
pub const BLIND_ALLEYS: &str = "blind-alleys";
pub const EASTCLIFF: &str = "eastcliff";
pub const BIG_HARP: &str = "big-harp";
pub const AUNT_MARY: &str = "aunt-mary";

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

pub fn thumb_and_pouch() -> Arc<GameSpec> {
    let mut spec = single_pass(THUMB_AND_POUCH, "Thumb and Pouch");
    for rule in tableau_rules(&mut spec) {
        rule.run.colour = ColourRule::Any;
        rule.run.suit = SuitRule::Different;
        rule.onto = rule.run;
        rule.empty = EmptyAccepts::Any;
    }
    validated(spec)
}

pub fn blind_alleys() -> Arc<GameSpec> {
    short_columns(BLIND_ALLEYS, "Blind Alleys", 6, 1)
}

pub fn eastcliff() -> Arc<GameSpec> {
    short_columns(EASTCLIFF, "Eastcliff", 7, 0)
}

pub fn big_harp() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(super::double_klondike::double_klondike());
    spec.id = GameId::new(BIG_HARP);
    spec.title = "Big Harp".into();
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(0),
    });
    spec.zones.push(ZoneSpec::new(
        "tableau10",
        ZoneRole::Tableau,
        Layout::FanDown,
        (9, 1),
    ));
    for rule in tableau_rules(&mut spec) {
        rule.empty = EmptyAccepts::Any;
    }
    let takeback = tableau_rules(&mut spec)
        .find(|rule| rule.from == ZoneRole::Tableau)
        .expect("tableau rule");
    let takeback = MoveRule {
        from: ZoneRole::Foundation,
        max_run: MaxRun::One,
        ..*takeback
    };
    spec.rules.push(takeback);
    validated(spec)
}

pub fn aunt_mary() -> Arc<GameSpec> {
    let mut spec = single_pass(AUNT_MARY, "Aunt Mary");
    keep_six_columns(&mut spec);
    spec.deal[0] = DealStep::OpenTails {
        role: ZoneRole::Tableau,
        columns: (1..=6).rev().map(|open| (6, open)).collect(),
    };
    validated(spec)
}

fn single_pass(id: &str, title: &str) -> GameSpec {
    Arc::unwrap_or_clone(build(
        GameId::new(id),
        title,
        1,
        Redeals::Limited(0),
        KlondikeLayout::Classic,
    ))
}

fn short_columns(id: &str, title: &str, columns: usize, recycles: u8) -> Arc<GameSpec> {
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

fn tableau_rules(spec: &mut GameSpec) -> impl Iterator<Item = &mut MoveRule> {
    spec.rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Tableau)
}

fn keep_six_columns(spec: &mut GameSpec) {
    let removed = spec
        .zones
        .pop()
        .expect("classic layout has seven tableau zones");
    debug_assert_eq!(removed.role, ZoneRole::Tableau);
}

fn validated(spec: GameSpec) -> Arc<GameSpec> {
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

pub const TRIGON: &str = "trigon";
pub const DOUBLE_TRIGON: &str = "double-trigon";

pub fn trigon() -> Arc<GameSpec> {
    suited_staircase(klondike(1), TRIGON, "Trigon")
}

pub fn double_trigon() -> Arc<GameSpec> {
    suited_staircase(
        super::double_klondike::double_klondike(),
        DOUBLE_TRIGON,
        "Double Trigon",
    )
}

fn suited_staircase(mut game: Arc<GameSpec>, id: &str, title: &str) -> Arc<GameSpec> {
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(id);
    spec.title = title.into();
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Unlimited,
    });
    spec.rules.retain(|rule| rule.from != ZoneRole::Foundation);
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

pub const KING_ALBERT: &str = "king-albert";
pub const RAGLAN: &str = "raglan";
pub const BRIGADE: &str = "brigade";
pub const STONEWALL: &str = "stonewall";

pub fn king_albert() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    single_use_reserves(
        KING_ALBERT,
        "King Albert",
        9,
        7,
        vec![DealStep::OpenStaircase(Tableau)],
        ColourRule::Alternating,
        false,
    )
}

pub fn raglan() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    single_use_reserves(
        RAGLAN,
        "Raglan",
        9,
        6,
        vec![
            DealStep::RankToSuitPiles {
                role: Foundation,
                rank: Rank::Ace,
            },
            DealStep::Heights {
                role: Tableau,
                heights: vec![1, 2, 3, 4, 5, 6, 7, 7, 7],
                face_up_tail: 7,
            },
        ],
        ColourRule::Alternating,
        false,
    )
}

pub fn brigade() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    single_use_reserves(
        BRIGADE,
        "Brigade",
        7,
        13,
        vec![
            DealStep::RankToSuitPiles {
                role: Foundation,
                rank: Rank::Ace,
            },
            DealStep::Heights {
                role: Tableau,
                heights: vec![5; 7],
                face_up_tail: 5,
            },
        ],
        ColourRule::Any,
        false,
    )
}

pub fn stonewall() -> Arc<GameSpec> {
    let deal = (0..6)
        .map(|row| DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: row % 2 == 1,
        })
        .collect();
    single_use_reserves(
        STONEWALL,
        "Stonewall",
        6,
        16,
        deal,
        ColourRule::Alternating,
        true,
    )
}

fn single_use_reserves(
    id: &str,
    title: &str,
    columns: u8,
    reserves: u8,
    mut deal: Vec<DealStep>,
    colour: ColourRule,
    packed: bool,
) -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve};
    let mut spec = tableau_reserve_base(id, title, columns, colour, packed);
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

pub const NEEDLE: &str = "needle";
pub const HAYSTACK: &str = "haystack";
pub const PITCHFORK: &str = "pitchfork";

pub fn needle() -> Arc<GameSpec> {
    single_reserve_stack(NEEDLE, "Needle", Some(18))
}

pub fn haystack() -> Arc<GameSpec> {
    single_reserve_stack(HAYSTACK, "Haystack", Some(8))
}

pub fn pitchfork() -> Arc<GameSpec> {
    single_reserve_stack(PITCHFORK, "Pitchfork", None)
}

fn single_reserve_stack(id: &str, title: &str, writable_capacity: Option<u8>) -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau};
    let mut spec = tableau_reserve_base(id, title, 9, ColourRule::Alternating, false);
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
    id: &str,
    title: &str,
    columns: u8,
    colour: ColourRule,
    packed: bool,
) -> GameSpec {
    use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};
    let mut spec = single_pass(id, title);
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

#[cfg(test)]
mod catalog_opening_tests {
    use super::*;
    use crate::engine::{registry, save::SaveGame, Action, Game as _, IllegalMove};
    use crate::Card;

    #[test]
    fn new_openings_have_their_own_hidden_patterns_and_replayable_stock_limits() {
        type Opening = (&'static str, &'static [u8], &'static [u8], usize, usize, u8);
        let cases: [Opening; 5] = [
            (THUMB_AND_POUCH, &[1, 2, 3, 4, 5, 6, 7], &[1; 7], 24, 4, 0),
            (BLIND_ALLEYS, &[3; 6], &[1; 6], 34, 4, 1),
            (EASTCLIFF, &[3; 7], &[1; 7], 31, 4, 0),
            (
                BIG_HARP,
                &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
                &[1; 10],
                49,
                8,
                0,
            ),
            (AUNT_MARY, &[6; 6], &[6, 5, 4, 3, 2, 1], 16, 4, 0),
        ];
        for (id, heights, tails, stock_count, homes, recycles) in cases {
            let entry = registry::lookup_str(id).unwrap();
            let mut game = entry.start(17).unwrap();
            let spec = game.spec();
            let columns = spec.zones_of(ZoneRole::Tableau);
            let stock = spec.first_of(ZoneRole::Stock).unwrap();
            let waste = spec.first_of(ZoneRole::Waste).unwrap();
            assert_eq!(spec.zones_of(ZoneRole::Foundation).len(), homes, "{id}");
            assert_eq!(game.zone(stock).len(), stock_count, "{id}");
            assert!(game.zone(stock).iter().all(|card| !card.face_up), "{id}");
            assert!(game.zone(waste).is_empty(), "{id}");
            assert_eq!(columns.len(), heights.len(), "{id}");
            for ((column, &height), &tail) in columns.into_iter().zip(heights).zip(tails) {
                let cards = game.zone(column);
                assert_eq!(cards.len(), usize::from(height), "{id}");
                for (i, card) in cards.iter().enumerate() {
                    assert_eq!(card.face_up, i >= usize::from(height - tail), "{id}");
                }
            }

            let opening = game.zone(stock).to_vec();
            let mut save = SaveGame::new(game.deal_id());
            for pass in 0..=recycles {
                for n in 0..stock_count {
                    game.apply(Action::Draw).unwrap();
                    save.actions.push(Action::Draw);
                    assert_eq!(game.zone(waste).len(), n + 1, "{id}");
                }
                if pass < recycles {
                    game.apply(Action::Draw).unwrap();
                    save.actions.push(Action::Draw);
                    assert_eq!(game.zone(stock), opening.as_slice(), "{id}");
                    assert!(game.zone(waste).is_empty(), "{id}");
                }
            }
            assert_eq!(
                game.check(Action::Draw),
                Err(IllegalMove::NoRedeals),
                "{id}"
            );
            assert_eq!(game.redeals_used(), recycles, "{id}");
            assert!(game.undo());
            assert!(game.can_apply(Action::Draw));
            assert!(game.redo());
            assert_eq!(
                game.check(Action::Draw),
                Err(IllegalMove::NoRedeals),
                "{id}"
            );
            let replay = SaveGame::decode(&save.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap();
            assert_eq!(replay.deal_id(), game.deal_id(), "{id}");
            assert_eq!(replay.view(), game.view(), "{id}");
        }
    }

    #[test]
    fn thumb_and_pouch_moves_descend_in_different_suits_not_different_colours() {
        let spec = thumb_and_pouch();
        let card = |rank, suit| Card { rank, suit };
        let hearts_eight = card(Rank::Eight, Suit::Hearts);
        let diamonds_seven = card(Rank::Seven, Suit::Diamonds);
        let clubs_seven = card(Rank::Seven, Suit::Clubs);
        let hearts_seven = card(Rank::Seven, Suit::Hearts);
        let diamonds_six = card(Rank::Six, Suit::Diamonds);
        for from in [ZoneRole::Tableau, ZoneRole::Waste, ZoneRole::Foundation] {
            let rule = spec
                .rules
                .iter()
                .find(|rule| rule.from == from && rule.to == ZoneRole::Tableau)
                .unwrap();
            for link in [rule.run, rule.onto] {
                assert!(link.holds(diamonds_seven, hearts_eight));
                assert!(link.holds(clubs_seven, hearts_eight));
                assert!(!link.holds(hearts_seven, hearts_eight));
                assert!(!link.holds(diamonds_six, hearts_eight));
            }
        }
    }

    #[test]
    fn only_aunt_mary_requires_kings_to_fill_gaps() {
        for (spec, expected) in [
            (thumb_and_pouch(), EmptyAccepts::Any),
            (blind_alleys(), EmptyAccepts::Any),
            (eastcliff(), EmptyAccepts::Any),
            (big_harp(), EmptyAccepts::Any),
            (aunt_mary(), EmptyAccepts::Rank(Rank::King)),
        ] {
            for from in [ZoneRole::Tableau, ZoneRole::Waste, ZoneRole::Foundation] {
                let rule = spec
                    .rules
                    .iter()
                    .find(|rule| rule.from == from && rule.to == ZoneRole::Tableau)
                    .unwrap();
                assert_eq!(rule.empty, expected, "{}", spec.id);
                if from != ZoneRole::Tableau {
                    assert_eq!(rule.max_run, MaxRun::One, "{}", spec.id);
                }
            }
        }
    }
}
