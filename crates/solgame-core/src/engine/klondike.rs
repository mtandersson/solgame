//! Klondike expressed as data. Equivalent to the legacy [`crate::Game`] engine.

use std::sync::Arc;

use super::spec::*;
use crate::games::klondike::{build, single_pass, tableau_rules, validated, ANY_COLOUR_SUIT};
use crate::{DrawProfile, KlondikeLayout, Rank};

// Compatibility paths for the public game declarations.
pub use crate::games::klondike::alaska::{alaska, ALASKA};
pub use crate::games::klondike::aunt_mary::{aunt_mary, AUNT_MARY};
pub use crate::games::klondike::big_harp::{big_harp, BIG_HARP};
pub use crate::games::klondike::blind_alleys::{blind_alleys, BLIND_ALLEYS};
pub use crate::games::klondike::draw_one::KLONDIKE_DRAW1;
pub use crate::games::klondike::draw_three::KLONDIKE_DRAW3;
pub use crate::games::klondike::eastcliff::{eastcliff, EASTCLIFF};
pub use crate::games::klondike::easthaven::{easthaven, EASTHAVEN};
pub use crate::games::klondike::klondike;
pub use crate::games::klondike::russian::{russian, RUSSIAN};
pub use crate::games::klondike::thoughtful::{thoughtful, THOUGHTFUL};
pub use crate::games::klondike::thumb_and_pouch::{thumb_and_pouch, THUMB_AND_POUCH};
pub use crate::games::klondike::whitehead::{whitehead, WHITEHEAD};
pub use crate::games::klondike::yukon::{yukon, YUKON};

pub const VEGAS_DRAW1: &str = "klondike-vegas-draw1";
pub const VEGAS_DRAW3: &str = "klondike-vegas-draw3";
pub(crate) const EASTHAVEN_OPENING_HEIGHT: u8 = 3;
pub(crate) const EASTHAVEN_ROW_WIDTH: DealRowWidth = DealRowWidth::AllowFinalPartial;
const YUKON_OPENING_UP: u8 = 5;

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
    use crate::{Card, Suit};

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
