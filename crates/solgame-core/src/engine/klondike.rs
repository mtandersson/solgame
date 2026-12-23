//! Klondike expressed as data.

use std::sync::Arc;

use super::spec::*;
use crate::games::klondike::{build, ANY_COLOUR_SUIT};
use crate::{DrawProfile, KlondikeLayout, Rank};

// Compatibility paths for the public game declarations.
pub use crate::games::klondike::agnes_sorel::{agnes_sorel, AGNES_SOREL};
pub use crate::games::klondike::alaska::{alaska, ALASKA};
pub use crate::games::klondike::athena::{athena, ATHENA};
pub use crate::games::klondike::aunt_mary::{aunt_mary, AUNT_MARY};
pub use crate::games::klondike::batsford_again::{batsford_again, BATSFORD_AGAIN};
pub use crate::games::klondike::big_harp::{big_harp, BIG_HARP};
pub use crate::games::klondike::blind_alleys::{blind_alleys, BLIND_ALLEYS};
pub use crate::games::klondike::brazilian::{brazilian, BRAZILIAN};
pub use crate::games::klondike::brigade::{brigade, BRIGADE};
pub use crate::games::klondike::carlton::{carlton, CARLTON};
pub use crate::games::klondike::double_easthaven::{double_easthaven, DOUBLE_EASTHAVEN};
pub use crate::games::klondike::double_trigon::{double_trigon, DOUBLE_TRIGON};
pub use crate::games::klondike::draw_one::KLONDIKE_DRAW1;
pub use crate::games::klondike::draw_three::KLONDIKE_DRAW3;
pub use crate::games::klondike::eastcliff::{eastcliff, EASTCLIFF};
pub use crate::games::klondike::easthaven::{easthaven, EASTHAVEN};
pub use crate::games::klondike::endless_harp::{endless_harp, ENDLESS_HARP};
pub use crate::games::klondike::eternal_triangle::{eternal_triangle, ETERNAL_TRIANGLE};
pub use crate::games::klondike::gold_mine::{gold_mine, GOLD_MINE};
pub use crate::games::klondike::harp::{harp, HARP};
pub use crate::games::klondike::haystack::{haystack, HAYSTACK};
pub use crate::games::klondike::inquisitor::{inquisitor, INQUISITOR};
pub use crate::games::klondike::irmgard::{irmgard, IRMGARD};
pub use crate::games::klondike::king_albert::{king_albert, KING_ALBERT};
pub use crate::games::klondike::klondike;
pub use crate::games::klondike::lady_jane::{lady_jane, LADY_JANE};
pub use crate::games::klondike::lanes::{lanes, LANES};
pub use crate::games::klondike::morehead::{morehead, MOREHEAD};
pub use crate::games::klondike::motley::{motley, MOTLEY};
pub use crate::games::klondike::needle::{needle, NEEDLE};
pub use crate::games::klondike::old_carlton::{old_carlton, OLD_CARLTON};
pub use crate::games::klondike::pantagruel::{pantagruel, PANTAGRUEL};
pub use crate::games::klondike::pas_seul::{pas_seul, PAS_SEUL};
pub use crate::games::klondike::pitchfork::{pitchfork, PITCHFORK};
pub use crate::games::klondike::raglan::{raglan, RAGLAN};
pub use crate::games::klondike::russian::{russian, RUSSIAN};
pub use crate::games::klondike::smokey::{smokey, SMOKEY};
pub use crate::games::klondike::somerset::{somerset, SOMERSET};
pub use crate::games::klondike::spike::{spike, SPIKE};
pub use crate::games::klondike::steve::{steve, STEVE};
pub use crate::games::klondike::stonewall::{stonewall, STONEWALL};
pub use crate::games::klondike::suit_triangle::{suit_triangle, SUIT_TRIANGLE};
pub use crate::games::klondike::thoughtful::{thoughtful, THOUGHTFUL};
pub use crate::games::klondike::thumb_and_pouch::{thumb_and_pouch, THUMB_AND_POUCH};
pub use crate::games::klondike::trigon::{trigon, TRIGON};
pub use crate::games::klondike::whitehead::{whitehead, WHITEHEAD};
pub use crate::games::klondike::whitehorse::{whitehorse, WHITEHORSE};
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
