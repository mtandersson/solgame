//! Hold a mouse button still on a pile, and the open cards that fit there light
//! up until it is released. The right button shows them sooner: a short right
//! click plays the card as before, and one held longer only shows. On a card
//! in a full cell or inside a column, the places where it can go light up instead.
use crate::{
    art::{focus_frame, rgb},
    generic_layout,
    table_input::DRAG_DISTANCE,
    GenericSpot,
};
use macroquad::prelude::*;
use solgame_app::{announcer::card_name, generic_board::GenericBoard, generic_table::GenericTable};
use solgame_core::engine::{Fit, RuleGame, ZoneId};
use std::cell::Cell;

/// A left press this long is hardly a click or the start of a drag.
const LEFT_AFTER: f64 = 0.4;
const RIGHT_AFTER: f64 = crate::frontend::RIGHT_CLICK_HOLD.as_secs_f64();
const COVERED: u32 = 0x8fd0ff;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Press {
    spot: GenericSpot,
    pub at: Vec2,
    since: f64,
    after: f64,
    /// Whether the right button may play the card when it is released soon.
    pub plays: bool,
}

impl Press {
    pub fn left(spot: GenericSpot, at: Vec2, now: f64) -> Self {
        Self {
            spot,
            at,
            since: now,
            after: LEFT_AFTER,
            plays: false,
        }
    }

    pub fn right(spot: GenericSpot, at: Vec2, now: f64, plays: bool) -> Self {
        Self {
            after: RIGHT_AFTER,
            plays,
            ..Self::left(spot, at, now)
        }
    }

    pub fn is_right(&self) -> bool {
        self.after == RIGHT_AFTER
    }

    pub fn shows(&self, now: f64) -> bool {
        now - self.since >= self.after
    }

    /// Whether the pointer left the spot, as in a drag.
    pub fn moved(&self, to: Vec2) -> bool {
        self.at.distance(to) > DRAG_DISTANCE
    }
}

thread_local! {
    static PRESS: Cell<Option<Press>> = const { Cell::new(None) };
}

pub fn set(press: Option<Press>) {
    PRESS.set(press);
}

pub fn press() -> Option<Press> {
    PRESS.get()
}

/// The pile or card to light something up for in this frame.
fn target(game: &RuleGame) -> Option<GenericSpot> {
    let press = press().filter(|press| press.shows(crate::ui_time::seconds()))?;
    let GenericSpot { zone, index } = press.spot;
    (game.asks_for_landings(zone, index) || game.takes_cards(zone)).then_some(press.spot)
}

/// The part of each card in `zone` that no other card hides.
fn visible(game: &RuleGame, board: &GenericBoard, zone: ZoneId) -> Vec<Option<Rect>> {
    let rects = board.card_rects(game, zone);
    let blockers: Vec<Rect> = game.spec().zones[zone.index()]
        .blocked_by
        .iter()
        .filter(|&&blocker| !game.zone(blocker).is_empty())
        .filter_map(|&blocker| board.slot(blocker))
        .collect();
    let mut covers = blockers;
    let mut parts: Vec<_> = rects
        .iter()
        .rev()
        .map(|&rect| {
            let part = covers
                .iter()
                .try_fold(rect, |part, &cover| uncovered(part, cover));
            covers.push(rect);
            part
        })
        .collect();
    parts.reverse();
    parts
}

/// The largest edge of `r` beside `cover`, if one is wide enough to see.
fn uncovered(r: Rect, cover: Rect) -> Option<Rect> {
    let Some(over) = r
        .intersect(cover)
        .filter(|over| over.w > 0.5 && over.h > 0.5)
    else {
        return Some(r);
    };
    [
        Rect::new(r.x, r.y, r.w, over.y - r.y),
        Rect::new(r.x, over.bottom(), r.w, r.bottom() - over.bottom()),
        Rect::new(r.x, r.y, over.x - r.x, r.h),
        Rect::new(over.right(), r.y, r.right() - over.right(), r.h),
    ]
    .into_iter()
    .filter(|part| part.w >= 4. && part.h >= 4.)
    .max_by(|a, b| (a.w * a.h).total_cmp(&(b.w * b.h)))
}

/// The cards to light up, with the part of each that can be seen. A card wholly
/// hidden in its pile is left out: showing it would tell where it lies.
fn seen(game: &RuleGame, board: &GenericBoard, spot: GenericSpot) -> Vec<(Fit, Rect)> {
    let GenericSpot { zone, index } = spot;
    let fits = if game.asks_for_landings(zone, index) {
        game.landings(zone, index)
    } else {
        game.fitting(zone)
    };
    fits.into_iter()
        .filter_map(|fit| {
            if game.zone(fit.zone).is_empty() {
                return Some((fit, board.slot(fit.zone)?));
            }
            let part = *visible(game, board, fit.zone).get(fit.index)?;
            Some((fit, part?))
        })
        .collect()
}

/// Solid yellow for a card that can go now, dashed blue for one still covered.
pub fn draw(active: &GenericTable, board: &GenericBoard) {
    let game = &active.game;
    let Some(to) = target(game) else { return };
    for (fit, rect) in seen(game, board, to) {
        crate::art::turned(rect, board.angle(fit.zone), || {
            let mut wash = if fit.now { YELLOW } else { rgb(COVERED) };
            wash.a = 0.28;
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, wash);
            if fit.now {
                draw_rectangle_lines(
                    rect.x - 4.,
                    rect.y - 4.,
                    rect.w + 8.,
                    rect.h + 8.,
                    10.,
                    BLACK,
                );
                draw_rectangle_lines(
                    rect.x - 3.,
                    rect.y - 3.,
                    rect.w + 6.,
                    rect.h + 6.,
                    7.,
                    YELLOW,
                );
            } else {
                // Inside the card, so that neighbours in a column stay apart.
                let inner = Rect::new(rect.x + 4., rect.y + 4., rect.w - 8., rect.h - 8.);
                focus_frame(inner, rgb(COVERED));
            }
        });
    }
}

/// What the message line says while the cards are lit.
pub fn message(active: &GenericTable) -> Option<String> {
    let game = &active.game;
    let to = target(game)?;
    let board = GenericBoard::new(game, generic_layout(active));
    let seen = seen(game, &board, to);
    let now = seen.iter().filter(|(fit, _)| fit.now).count();
    if game.asks_for_landings(to.zone, to.index) {
        let card = game.zone(to.zone).get(to.index)?;
        return Some(places(&card_name(card.card), now, seen.len() - now));
    }
    let top = game.zone(to.zone).last().filter(|card| card.face_up);
    let place = top.map_or_else(
        || "here".into(),
        |card| format!("on {}", card_name(card.card)),
    );
    Some(summary(&place, now, seen.len() - now))
}

/// Where one card can go.
fn places(card: &str, now: usize, later: usize) -> String {
    let count = |count: usize| match count {
        1 => "1 place".to_owned(),
        _ => format!("{count} places"),
    };
    match (now, later) {
        (0, 0) => format!("No place in sight for {card}."),
        (_, 0) => format!("{} for {card} now.", count(now)),
        (0, _) => format!("{} for {card} once free.", count(later)),
        _ => format!("{} for {card} now, {later} more once free.", count(now)),
    }
}

fn summary(place: &str, now: usize, later: usize) -> String {
    let cards = |count: usize| match count {
        1 => "1 open card".to_owned(),
        _ => format!("{count} open cards"),
    };
    match (now, later) {
        (0, 0) => format!("No open card fits {place}."),
        (_, 0) => format!("Fits {place} now: {}.", cards(now)),
        (0, _) => format!("Fits {place} once free: {}.", cards(later)),
        _ => format!("Fits {place}: {} now, {later} more once free.", cards(now)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::ZoneRole;

    #[test]
    fn a_short_press_shows_nothing_and_the_right_button_is_sooner() {
        let at = vec2(10., 10.);
        let spot = GenericSpot {
            zone: ZoneId(0),
            index: 0,
        };
        let left = Press::left(spot, at, 5.);
        let right = Press::right(spot, at, 5., true);
        assert!(!left.shows(5.3) && right.shows(5.3) && left.shows(5.5));
        assert!(!right.shows(5.1));
        assert!(right.is_right() && !left.is_right());
        assert!(!left.moved(at + vec2(3., 3.)) && left.moved(at + vec2(9., 0.)));
    }

    #[test]
    fn a_covered_card_is_marked_on_its_strip_only() {
        let card = Rect::new(0., 0., 80., 110.);
        let next = Rect::new(0., 20., 80., 110.);
        assert_eq!(uncovered(card, next), Some(Rect::new(0., 0., 80., 20.)));
        assert_eq!(uncovered(card, card), None);
        assert_eq!(uncovered(card, Rect::new(200., 0., 80., 110.)), Some(card));
    }

    #[test]
    fn cards_hidden_in_the_waste_are_not_given_away() {
        let mut active = GenericTable::new("klondike-draw1", 5).unwrap();
        for _ in 0..12 {
            active.draw();
        }
        let game = &active.game;
        let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
        assert_eq!(game.zone(waste).len(), 12);
        let board = GenericBoard::new(game, generic_layout(&active));
        let parts = visible(game, &board, waste);
        assert!(parts[..11].iter().all(Option::is_none));
        assert!(parts[11].is_some());
        for to in game.spec().zones_of(ZoneRole::Tableau) {
            for (fit, _) in seen(
                game,
                &board,
                GenericSpot {
                    zone: to,
                    index: game.zone(to).len().saturating_sub(1),
                },
            ) {
                assert!(fit.zone != waste || fit.index == 11);
                assert!(game.zone(fit.zone)[fit.index].face_up);
            }
        }
    }

    #[test]
    fn the_message_for_a_cell_counts_places() {
        let text = |now, later| places("five of hearts", now, later);
        assert_eq!(text(0, 0), "No place in sight for five of hearts.");
        assert_eq!(text(1, 0), "1 place for five of hearts now.");
        assert_eq!(text(0, 2), "2 places for five of hearts once free.");
        assert_eq!(
            text(2, 1),
            "2 places for five of hearts now, 1 more once free."
        );
    }

    #[test]
    fn the_message_counts_both_kinds() {
        assert_eq!(summary("here", 0, 0), "No open card fits here.");
        assert_eq!(summary("here", 1, 0), "Fits here now: 1 open card.");
        assert_eq!(summary("here", 0, 2), "Fits here once free: 2 open cards.");
        assert_eq!(
            summary("here", 1, 2),
            "Fits here: 1 open card now, 2 more once free."
        );
    }
}
