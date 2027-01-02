//! One animation queue for card moves and undo, shared by every variant.
//!
//! The model never waits for motion. The renderer reports where every physical
//! card of the board is, face up or down; when a card's resting place or side
//! differs from the previous frame it glides from the old place (or its current
//! glide position) to the new one, turning on the way if its side changed.
//! Gliding cards are held back from the board pass and drawn on top at the end.
use crate::art::{needs_label, strip_above, BackTheme};
use macroquad::prelude::Rect;
use solgame_core::{
    engine::{CardInstanceId, ZoneId},
    Card,
};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    f32::consts::PI,
};

const DURATION: f64 = 0.18;
/// A turned card narrows to an edge and widens again over this long.
pub const FLIP: f64 = 0.2;

/// Both durations follow the player's animation speed (#498). They are only
/// read while animations are enabled, which `begin` ties to a non-zero scale.
fn duration() -> f64 {
    DURATION * f64::from(crate::motion_speed::stretch())
}
fn flip() -> f64 {
    FLIP * f64::from(crate::motion_speed::stretch())
}
const MIN_TRAVEL: f32 = 1.0;

/// Where one physical card rests this frame.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub zone: ZoneId,
    /// The zone's own slot. When it changes, the layout moved, not the card.
    pub slot: Rect,
    pub rect: Rect,
    /// How far the card is turned around its centre, in radians.
    pub angle: f32,
    pub face_up: bool,
    /// The strip of it that shows, if that is too low for its face and wears a
    /// label.
    pub label: Option<f32>,
    /// False for a card hidden under the top of a stacked pile.
    pub visible: bool,
}

/// How the board pass draws a card it reported.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Show {
    /// At its place.
    Rest,
    /// At its place, part way (0..1) through turning to its current side.
    Turning(f32),
    /// Not at all: it is on its way, and `finish` returns it if it shows.
    Away,
}

/// A card to draw above the board.
#[derive(Clone, Copy, Debug)]
pub struct Flown {
    pub card: Card,
    pub rect: Rect,
    pub angle: f32,
    /// The side it ends on, and how far it has turned to it.
    pub face_up: bool,
    pub turn: Option<f32>,
    /// The labels at both ends of its trip.
    ends: [Option<f32>; 2],
    /// The height of its label, if it shows one now.
    pub label: Option<f32>,
}

#[derive(Clone, Copy)]
struct Flight {
    from: Rect,
    to: Rect,
    /// The angles at both ends.
    angles: (f32, f32),
    start: f64,
    /// When the turn to the current side began.
    turn: Option<f64>,
    /// The label it set off with. It keeps that look for the whole trip.
    label: Option<f32>,
    /// It left its pile, rather than shifting within it.
    crossed: bool,
    /// It could be seen at one end of the trip.
    shown: bool,
}

impl Flight {
    /// A card that turns on the way travels as long as the turn takes.
    fn span(&self) -> f64 {
        if self.turn.is_some() {
            flip()
        } else {
            duration()
        }
    }

    fn travelling(&self, now: f64) -> bool {
        apart(self.from, self.to) && now - self.start < self.span()
    }

    fn turning(&self, now: f64) -> Option<f32> {
        let phase = (now - self.turn?) / flip();
        (0.0..1.0).contains(&phase).then_some(phase as f32)
    }

    /// Where it is drawn now, and at which angle.
    fn at(&self, now: f64) -> (Rect, f32) {
        let t = cardkit::animation_progress(now - self.start, self.span());
        // A turning card shows its new side half way, so it must not have
        // arrived (and slipped under its pile) by then.
        let t = if self.turn.is_some() {
            (t * t * (3.0 - 2.0 * t)) as f32
        } else {
            ease(t)
        };
        let (from, to) = self.angles;
        (lerp(self.from, self.to, t), from + half_turn(to - from) * t)
    }
}

/// The shorter way round: a card looks the same after half a turn.
fn half_turn(angle: f32) -> f32 {
    angle - (angle / PI).round() * PI
}

fn apart(a: Rect, b: Rect) -> bool {
    (a.x - b.x).abs().max((a.y - b.y).abs()) > MIN_TRAVEL
}

#[derive(Default)]
pub struct Flights {
    capturing: bool,
    now: f64,
    last: HashMap<CardInstanceId, Place>,
    seen: HashMap<CardInstanceId, Place>,
    flying: HashMap<CardInstanceId, Flight>,
    overlay: Vec<(ZoneId, bool, Flown)>,
    /// The pile being reported, once one of its cards is in the overlay.
    lifting: Option<ZoneId>,
    enabled: bool,
    back: BackTheme,
}

fn ease(t: f64) -> f32 {
    (1.0 - (1.0 - t).powi(3)) as f32
}

fn lerp(a: Rect, b: Rect, t: f32) -> Rect {
    Rect::new(
        a.x + (b.x - a.x) * t,
        a.y + (b.y - a.y) * t,
        a.w + (b.w - a.w) * t,
        a.h + (b.h - a.h) * t,
    )
}

/// The label of a card while cards of its pile move, `gap` of it showing now. It
/// stays if the card set off with one, unless its face fits for good, and is
/// never lower or higher than at both ends of the trip.
pub fn moving_label(card: Rect, [from, to]: [Option<f32>; 2], gap: f32) -> Option<f32> {
    let from = from?;
    if to.is_none() && !needs_label(card, gap) {
        return None;
    }
    // Until its face fits, the label fills the strip.
    let to = to.unwrap_or(gap);
    Some(gap.clamp(from.min(to), from.max(to)))
}

impl Flights {
    /// Start a board pass. When `enabled` is false all motion is dropped, so
    /// the final board is always the one shown.
    pub fn begin(&mut self, now: f64, enabled: bool) {
        self.enabled = enabled && crate::motion_speed::animated();
        self.capturing = true;
        self.now = now;
        self.overlay.clear();
        self.lifting = None;
        self.last = std::mem::take(&mut self.seen);
        if self.enabled {
            self.flying
                .retain(|_, f| f.travelling(now) || f.turning(now).is_some());
        } else {
            self.last.clear();
            self.flying.clear();
        }
    }

    /// Forget every position: a new deal, variant or resume must not glide.
    pub fn reset(&mut self) {
        self.last.clear();
        self.seen.clear();
        self.flying.clear();
        self.overlay.clear();
    }

    /// The theme shown on the back of a moving card.
    pub fn set_back(&mut self, back: BackTheme) {
        self.back = back;
    }

    pub fn back(&self) -> BackTheme {
        self.back
    }

    /// The label a card at rest wore when others in its pile began to move. It
    /// keeps that look, as they do, until they land.
    pub fn keep_look(&mut self, id: CardInstanceId) -> Option<f32> {
        let at = self.seen.get_mut(&id)?;
        if let Some(last) = self.last.get(&id) {
            at.label = last.label;
        }
        at.label
    }

    /// Where a card that covers its neighbour in the pile is drawn now. None
    /// while it is still on its way from another pile, or narrows as it turns.
    pub fn covering(&self, id: CardInstanceId) -> Option<Rect> {
        match self.flying.get(&id) {
            Some(flight) if flight.travelling(self.now) => {
                let covers = !flight.crossed && flight.turning(self.now).is_none();
                covers.then(|| flight.at(self.now).0)
            }
            _ => self.seen.get(&id).map(|at| at.rect),
        }
    }

    pub fn active(&self) -> bool {
        !self.flying.is_empty()
    }

    /// Report a dragged card, drawn elsewhere at `at.rect`. Once released it
    /// glides from there to wherever the board puts it.
    pub fn hold(&mut self, id: CardInstanceId, at: Place) {
        if self.capturing {
            self.flying.remove(&id);
            // It shows under the pointer, whatever its own pile hides.
            let visible = true;
            self.seen.insert(id, Place { visible, ..at });
        }
    }

    /// Report where a card rests, bottom to top of each pile, and learn how to
    /// draw it there. Outside a pass nothing is remembered and every card is
    /// at rest. Once a card of a pile flies, those above it are drawn with it,
    /// even at rest, so it never crosses over cards that cover it.
    pub fn place(&mut self, id: CardInstanceId, card: Card, at: Place) -> Show {
        let show = self.follow(id, card, at);
        let turn = match show {
            Show::Away => return show,
            Show::Turning(phase) => Some(phase),
            Show::Rest => None,
        };
        if self.lifting != Some(at.zone) || !at.visible {
            return show;
        }
        let flown = Flown {
            card,
            rect: at.rect,
            angle: at.angle,
            face_up: at.face_up,
            turn,
            ends: [self.keep_look(id), at.label],
            label: None,
        };
        self.overlay.push((at.zone, false, flown));
        Show::Away
    }

    fn follow(&mut self, id: CardInstanceId, card: Card, at: Place) -> Show {
        if !self.capturing {
            return Show::Rest;
        }
        self.seen.insert(id, at);
        let now = self.now;
        let Some(prev) = self.last.get(&id) else {
            return Show::Rest;
        };
        if prev.zone == at.zone && prev.slot != at.slot {
            // The window or layout changed under a card that stayed put.
            self.flying.remove(&id);
            return Show::Rest;
        }
        let turned = prev.face_up != at.face_up;
        if turned || apart(prev.rect, at.rect) {
            // Moved again mid-glide: restart from where it is drawn now.
            let old = self.flying.get(&id);
            let turn = match old.and_then(|f| f.turning(now)) {
                // Turned back half way: show the same edge from the other side.
                Some(phase) if turned => Some(now - (1.0 - f64::from(phase)) * flip()),
                Some(_) => old.and_then(|f| f.turn),
                None => turned.then_some(now),
            };
            let (from, angle) = old.map_or((prev.rect, prev.angle), |f| f.at(now));
            let flight = Flight {
                from,
                to: at.rect,
                angles: (angle, at.angle),
                start: now,
                turn,
                label: old.map_or(prev.label, |f| f.label),
                crossed: prev.zone != at.zone || old.is_some_and(|f| f.crossed),
                shown: prev.visible || at.visible || old.is_some_and(|f| f.shown),
            };
            self.flying.insert(id, flight);
        }
        let Some(flight) = self.flying.get(&id) else {
            return Show::Rest;
        };
        let turn = flight.turning(now);
        if !flight.travelling(now) {
            return turn.map_or(Show::Rest, Show::Turning);
        }
        // Landed before the rest of its pile, it still knows how it set off.
        if let Some(seen) = self.seen.get_mut(&id) {
            seen.label = flight.label;
        }
        if flight.shown {
            let (rect, angle) = flight.at(now);
            let flown = Flown {
                card,
                rect,
                angle,
                face_up: at.face_up,
                turn,
                ends: [flight.label, at.label],
                label: None,
            };
            self.overlay.push((at.zone, flight.crossed, flown));
            self.lifting = Some(at.zone);
        }
        Show::Away
    }

    /// Cards gliding this frame, to be drawn above the board in this order.
    /// Piles that only close up come first. A pile that receives a card keeps
    /// its own order, so a card slipped in at the bottom arrives underneath.
    pub fn finish(&mut self) -> Vec<Flown> {
        self.capturing = false;
        let mut overlay = std::mem::take(&mut self.overlay);
        let receiving: HashSet<ZoneId> = overlay
            .iter()
            .filter(|(_, crossed, _)| *crossed)
            .map(|&(zone, ..)| zone)
            .collect();
        overlay.sort_by_key(|(zone, ..)| receiving.contains(zone));
        let labels: Vec<Option<f32>> = overlay
            .iter()
            .enumerate()
            .map(|(i, (zone, crossed, card))| {
                let above = overlay[i + 1..].iter().take_while(|(z, ..)| z == zone);
                above
                    // One from another pile only passes over those that stayed.
                    .filter(|(_, arriving, _)| *crossed || !arriving)
                    .filter(|(.., next)| card.angle == 0. && next.angle == 0.)
                    .filter(|(.., next)| next.turn.is_none())
                    .filter_map(|(.., next)| strip_above(card.rect, next.rect))
                    .min_by(f32::total_cmp)
                    .and_then(|gap| moving_label(card.rect, card.ends, gap))
            })
            .collect();
        overlay
            .into_iter()
            .zip(labels)
            .map(|((.., flown), label)| Flown { label, ..flown })
            .collect()
    }
}

thread_local! {
    static FLIGHTS: RefCell<Flights> = RefCell::new(Flights::default());
}

pub fn with<R>(f: impl FnOnce(&mut Flights) -> R) -> R {
    FLIGHTS.with(|flights| f(&mut flights.borrow_mut()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::vec2;
    use solgame_core::{Rank, Suit};

    const CARD: Card = Card {
        suit: Suit::Hearts,
        rank: Rank::Seven,
    };
    const A: CardInstanceId = CardInstanceId(0);
    const B: CardInstanceId = CardInstanceId(1);

    fn at(zone: u16, x: f32, y: f32, face_up: bool) -> Place {
        Place {
            zone: ZoneId(zone),
            slot: Rect::new(x, 0., 10., 14.),
            rect: Rect::new(x, y, 10., 14.),
            angle: 0.,
            face_up,
            label: None,
            visible: true,
        }
    }

    /// One frame: how each card is drawn, and what flies above the board.
    fn frame(
        f: &mut Flights,
        now: f64,
        cards: &[(CardInstanceId, Place)],
    ) -> (Vec<Show>, Vec<Flown>) {
        f.begin(now, true);
        let shows = cards
            .iter()
            .map(|&(id, place)| f.place(id, CARD, place))
            .collect();
        (shows, f.finish())
    }

    #[test]
    fn a_moved_card_glides_then_settles_and_disabled_motion_never_glides() {
        let mut f = Flights::default();
        let (a, b) = (at(0, 0., 0., true), at(1, 100., 0., true));
        assert_eq!(frame(&mut f, 0.0, &[(A, a)]).0, [Show::Rest]);
        let (shows, flown) = frame(&mut f, 0.1, &[(A, b)]);
        assert_eq!(shows, [Show::Away], "first frame is held back");
        assert_eq!((flown.len(), flown[0].rect.x, flown[0].turn), (1, 0., None));
        let (shows, _) = frame(&mut f, 0.1 + DURATION + 0.01, &[(A, b)]);
        assert_eq!(shows, [Show::Rest]);
        assert!(!f.active());

        let mut g = Flights::default();
        for (now, place) in [(0.0, a), (0.1, b)] {
            g.begin(now, false);
            assert_eq!(g.place(A, CARD, place), Show::Rest);
            assert!(g.finish().is_empty());
        }
    }

    #[test]
    fn a_face_down_card_turns_on_the_way_and_undo_turns_it_back() {
        let mut f = Flights::default();
        let (from, to) = (at(0, 0., 0., false), at(1, 100., 0., true));
        // The other card's back occupies the destination until the move.
        frame(&mut f, 0.0, &[(A, from), (B, at(1, 100., 0., false))]);
        let shifted = at(1, 100., 4., false);
        let (shows, flown) = frame(&mut f, 0.1, &[(A, to), (B, shifted)]);
        assert_eq!(shows, [Show::Away, Show::Away]);
        assert_eq!((flown[0].face_up, flown[0].turn), (true, Some(0.0)));
        assert_eq!(flown[1].turn, None, "only the moved card turns");
        let (_, flown) = frame(&mut f, 0.1 + FLIP / 2., &[(A, to), (B, shifted)]);
        assert!(flown[0].rect.x > 0. && flown[0].rect.x < 100.);
        assert!((flown[0].turn.unwrap() - 0.5).abs() < 1e-4);
        let (shows, _) = frame(&mut f, 0.4, &[(A, to), (B, shifted)]);
        assert_eq!(shows, [Show::Rest; 2]);

        let (shows, flown) = frame(&mut f, 0.5, &[(A, from)]);
        assert_eq!(shows, [Show::Away]);
        assert_eq!((flown[0].face_up, flown[0].turn), (false, Some(0.0)));
    }

    #[test]
    fn a_card_undone_half_way_through_its_turn_shows_the_same_edge() {
        let mut f = Flights::default();
        let (from, to) = (at(0, 0., 0., false), at(1, 100., 0., true));
        frame(&mut f, 0.0, &[(A, from)]);
        frame(&mut f, 0.1, &[(A, to)]);
        let (_, flown) = frame(&mut f, 0.1 + FLIP * 0.25, &[(A, from)]);
        assert!(flown[0].rect.x > 0., "it starts from where it was drawn");
        assert!((flown[0].turn.unwrap() - 0.75).abs() < 1e-4);
    }

    #[test]
    fn a_card_revealed_in_place_turns_once() {
        let mut f = Flights::default();
        let (down, up) = (at(0, 0., 0., false), at(0, 0., 0., true));
        frame(&mut f, 0.0, &[(A, down)]);
        assert_eq!(frame(&mut f, 0.1, &[(A, up)]).0, [Show::Turning(0.0)]);
        let (shows, _) = frame(&mut f, 0.1 + FLIP + 0.01, &[(A, up)]);
        assert_eq!(shows, [Show::Rest], "the turn ends and does not repeat");
    }

    #[test]
    fn a_card_slipped_in_at_the_bottom_flies_under_its_new_pile_only() {
        let mut f = Flights::default();
        let other = CardInstanceId(2);
        frame(
            &mut f,
            0.0,
            &[
                (A, at(0, 0., 0., false)),
                (B, at(1, 50., 0., true)),
                (other, at(2, 90., 9., true)),
            ],
        );
        let (_, flown) = frame(
            &mut f,
            0.1,
            &[
                (A, at(1, 50., 0., true)),
                (B, at(1, 50., 9., true)),
                (other, at(2, 90., 0., true)),
            ],
        );
        let from: Vec<f32> = flown.iter().map(|f| f.rect.x).collect();
        assert_eq!(from, [90., 0., 50.]);

        // The pile has closed up, but the turning card is still on its way.
        let landing = 0.1 + (DURATION + FLIP) / 2.;
        let pile = [(A, at(1, 50., 0., true)), (B, at(1, 50., 9., true))];
        let (shows, flown) = frame(&mut f, landing, &pile);
        assert_eq!(shows, [Show::Away; 2]);
        assert_eq!((flown.len(), flown[1].rect), (2, pile[1].1.rect));
        assert_eq!(frame(&mut f, 0.4, &pile).0, [Show::Rest; 2]);
    }

    #[test]
    fn a_card_swings_the_shorter_way_round_to_a_turned_pile() {
        let turned = |place: Place, angle: f32| Place { angle, ..place };
        for (from, to, middle) in [(0.2, 0.6, 0.4), (0.1, PI - 0.3, -0.1)] {
            let mut f = Flights::default();
            frame(&mut f, 0.0, &[(A, turned(at(0, 0., 0., false), from))]);
            let pile = [(A, turned(at(1, 90., 0., true), to))];
            frame(&mut f, 0.1, &pile);
            let (_, flown) = frame(&mut f, 0.1 + FLIP / 2., &pile);
            assert!((flown[0].angle - middle).abs() < 1e-3);
        }
    }

    #[test]
    fn covered_cards_fly_only_when_one_end_of_the_trip_shows() {
        let hidden = |place: Place| Place {
            visible: false,
            ..place
        };
        let mut f = Flights::default();
        let (from, to) = (at(0, 0., 0., true), hidden(at(1, 100., 0., true)));
        frame(&mut f, 0.0, &[(A, from), (B, hidden(from))]);
        let (shows, flown) = frame(&mut f, 0.1, &[(A, to), (B, to)]);
        assert_eq!(shows, [Show::Away; 2], "neither has arrived yet");
        assert_eq!(flown.len(), 1);
    }

    #[test]
    fn resets_layout_changes_and_frames_outside_a_pass_do_not_glide() {
        let mut f = Flights::default();
        frame(&mut f, 0.0, &[(A, at(0, 0., 0., true))]);
        f.reset();
        assert_eq!(
            frame(&mut f, 0.1, &[(A, at(1, 50., 0., true))]).0,
            [Show::Rest]
        );
        // The same pile somewhere else: the window was resized.
        assert_eq!(
            frame(&mut f, 0.2, &[(A, at(1, 70., 0., true))]).0,
            [Show::Rest]
        );
        // A dialog redraws the board without a pass.
        assert_eq!(f.place(A, CARD, at(2, 0., 0., true)), Show::Rest);
        assert_eq!(
            frame(&mut f, 0.3, &[(A, at(1, 70., 0., true))]).0,
            [Show::Rest]
        );
    }

    #[test]
    fn a_label_ends_at_the_nearest_card_and_outlives_a_drag() {
        let labelled = |place: Place| Place {
            label: Some(3.),
            ..place
        };
        let other = CardInstanceId(2);
        // The last card of a pile returns to the middle of it.
        let mut f = Flights::default();
        let (low, mid, high) = (
            at(0, 0., 0., true),
            at(0, 0., 3., true),
            at(0, 0., 6., true),
        );
        frame(
            &mut f,
            0.0,
            &[(A, labelled(low)), (other, labelled(mid)), (B, high)],
        );
        let shifted = labelled(at(0, 0., -2., true));
        let pile = [(A, shifted), (B, labelled(mid)), (other, high)];
        let (_, flown) = frame(&mut f, 0.1, &pile);
        assert_eq!(flown[0].label, Some(3.));

        // A card comes straight down from another pile while its new one closes up.
        let mut f = Flights::default();
        let away = Place {
            zone: ZoneId(1),
            ..at(0, 0., -9., true)
        };
        frame(&mut f, 0.0, &[(A, labelled(low)), (other, mid), (B, away)]);
        let pile = [
            (A, shifted),
            (other, labelled(at(0, 0., 1., true))),
            (B, high),
        ];
        frame(&mut f, 0.1, &pile);
        for step in 0..18 {
            let (_, flown) = frame(&mut f, 0.1 + f64::from(step) / 100., &pile);
            assert!((flown[0].label.unwrap() - 3.).abs() < 0.01);
        }

        // One that lands before its pile is still waits to change with the others.
        let mut f = Flights::default();
        frame(&mut f, 0.0, &[(A, low), (other, mid)]);
        let slow = |face_up| at(0, 0., if face_up { 9. } else { -9. }, face_up);
        frame(&mut f, 0.1, &[(A, low), (other, mid), (B, slow(false))]);
        let pile = [(A, labelled(low)), (other, labelled(high)), (B, slow(true))];
        for now in [0.2, 0.3, 0.2 + DURATION + 0.01] {
            f.begin(now, true);
            for (id, place) in pile {
                f.place(id, CARD, place);
            }
            assert_eq!([A, other].map(|id| f.keep_look(id)), [None; 2], "{now}");
            f.finish();
        }

        // Two cards let go under the pointer.
        let mut f = Flights::default();
        f.begin(0.0, true);
        let dragged = |place: Place| Place {
            rect: place.rect.offset(vec2(90., 0.)),
            ..place
        };
        f.hold(A, dragged(labelled(low)));
        f.hold(B, dragged(mid));
        f.finish();
        let home = [(A, labelled(low)), (B, mid)];
        for now in [0.1, 0.2] {
            let (_, flown) = frame(&mut f, now, &home);
            assert_eq!(flown[0].label, Some(3.));
        }
    }

    #[test]
    fn a_card_that_turns_as_it_slides_covers_nothing() {
        let mut f = Flights::default();
        frame(&mut f, 0.0, &[(A, at(0, 0., 0., false))]);
        frame(&mut f, 0.1, &[(A, at(0, 0., 5., true))]);
        assert!(f.covering(A).is_none());
        frame(&mut f, 0.4, &[(A, at(0, 0., 5., true))]);
        assert!(f.covering(A).is_some());
    }

    #[test]
    fn a_released_card_glides_from_the_pointer_to_where_it_rests() {
        let mut f = Flights::default();
        let home = at(0, 0., 0., true);
        frame(&mut f, 0.0, &[(A, home)]);
        f.begin(0.1, true);
        f.hold(A, at(0, 300., 300., true));
        assert!(f.finish().is_empty(), "a held card is drawn by the drag");
        let pointer = Place {
            rect: Rect::new(300., 300., 10., 14.),
            ..home
        };
        f.begin(0.2, true);
        f.hold(A, pointer);
        f.finish();
        let (shows, flown) = frame(&mut f, 0.3, &[(A, home)]);
        assert_eq!(shows, [Show::Away], "glides back instead of snapping");
        assert_eq!(flown[0].rect.x, 300.);

        // Dropped under another card, as the second of a removed pair.
        let hidden = |place: Place| Place {
            visible: false,
            ..place
        };
        f.begin(1.0, true);
        f.hold(A, hidden(pointer));
        f.finish();
        let (_, flown) = frame(&mut f, 1.1, &[(A, hidden(at(1, 90., 0., true)))]);
        assert_eq!((flown.len(), flown[0].rect.x), (1, 300.));
    }

    #[test]
    fn animation_speed_scales_glides_and_turns_and_instant_never_animates() {
        use crate::motion_speed::{set_for_test, Speed};
        let shown_at = |speed: Speed, to: Place, after: f64| {
            set_for_test(speed);
            let mut f = Flights::default();
            frame(&mut f, 0.0, &[(A, at(0, 0., 0., false))]);
            frame(&mut f, 0.1, &[(A, to)]);
            frame(&mut f, 0.1 + after, &[(A, to)]).0[0]
        };
        let moved = at(1, 100., 0., false);
        let after = DURATION + 0.01;
        assert_eq!(shown_at(Speed::Normal, moved, after), Show::Rest);
        assert_eq!(shown_at(Speed::Slow, moved, after), Show::Away);
        let half = DURATION / 2. + 0.01;
        assert_eq!(shown_at(Speed::Fast, moved, half), Show::Rest);
        assert_eq!(shown_at(Speed::Normal, moved, half), Show::Away);
        assert_eq!(shown_at(Speed::Instant, moved, 0.0), Show::Rest);
        let turned = at(0, 0., 0., true);
        assert_eq!(shown_at(Speed::Instant, turned, 0.0), Show::Rest);
        assert!(matches!(
            shown_at(Speed::Slow, turned, FLIP),
            Show::Turning(_)
        ));
        set_for_test(Speed::Normal);
    }
}
