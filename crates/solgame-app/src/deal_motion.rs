//! Dealing presentation only. The model and settled hitboxes never move.
//!
//! A deal sends the cards out one at a time from the deck, in dealing order
//! (row by row across the columns). Cards that have not left yet stay hidden in
//! the deck, flying cards are drawn above the board, and landed cards are drawn
//! as usual, so any input can finish the deal at once.
use macroquad::prelude::Rect;

#[derive(Clone, Copy, Default)]
pub struct DealMotion {
    time: Option<f32>,
    spider_stock_row: bool,
    /// Steps left that may include loading work, not time spent dealing.
    starting: u8,
}

/// Where one dealt card is in its journey this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dealt {
    /// Still in the deck: not drawn.
    Waiting,
    /// On its way, drawn at this rect above the board.
    Flying(Rect),
    /// At rest where the model puts it.
    Landed,
}

impl DealMotion {
    /// Time over which the deal is spread, whatever the card count.
    const SPAN: f32 = 0.9;
    const FLIGHT: f32 = 0.3;
    /// A long first frame (start-up work) must not eat the animation.
    const MAX_STEP: f32 = 0.05;

    /// The spread and per-card flight times follow the animation speed (#498).
    fn span() -> f32 {
        Self::SPAN * crate::motion_speed::stretch()
    }
    fn flight() -> f32 {
        Self::FLIGHT * crate::motion_speed::stretch()
    }
    fn duration() -> f32 {
        Self::span() + Self::flight()
    }

    pub fn begin(&mut self, reduced_motion: bool) {
        *self = Self {
            time: (!reduced_motion && crate::motion_speed::animated()).then_some(0.0),
            spider_stock_row: false,
            starting: 2,
        };
    }

    pub fn begin_spider_stock_row(&mut self, reduced_motion: bool) {
        self.begin(reduced_motion);
        self.spider_stock_row = self.active();
    }

    pub fn is_spider_stock_row(self) -> bool {
        self.active() && self.spider_stock_row
    }

    pub fn advance(&mut self, dt: f32, interrupted: bool) {
        if interrupted {
            self.time = None;
        } else if let Some(time) = self.time {
            let step = if dt.is_finite() && dt > 0.0 {
                // The first step may be short, before the cards were first
                // drawn, and the second then holds that slow frame. All
                // later frames honor elapsed time, not frame count.
                if self.starting > 0 {
                    self.starting -= 1;
                    dt.min(Self::MAX_STEP)
                } else {
                    dt
                }
            } else {
                0.0
            };
            let time = time + step;
            self.time = (time < Self::duration()).then_some(time);
        }
    }

    pub fn active(self) -> bool {
        self.time.is_some()
    }

    /// Position in dealing order of card `index` of `column`: cards go out
    /// one row at a time, left to right, skipping columns that are shorter.
    pub fn rank(lens: &[usize], column: usize, index: usize) -> usize {
        let earlier_rows: usize = lens.iter().map(|&len| len.min(index)).sum();
        let this_row = lens[..column.min(lens.len())]
            .iter()
            .filter(|&&len| len > index)
            .count();
        earlier_rows + this_row
    }

    pub fn landed(self, rank: usize, total: usize) -> bool {
        matches!(
            self.place(Rect::default(), rank, total, Rect::default()),
            Dealt::Landed
        )
    }

    fn delay(rank: usize, total: usize) -> f32 {
        Self::span() * rank as f32 / total.max(1) as f32
    }

    /// Cards that haven't left the source, excluding cards already in flight.
    pub fn waiting(self, total: usize) -> usize {
        self.time.map_or(0, |time| {
            (0..total)
                .filter(|&rank| time <= Self::delay(rank, total))
                .count()
        })
    }

    /// The rendered depth represents the fraction left, not the physical
    /// number of overlapping sprites. A one-card stack has only its top back.
    pub fn source_layers(self, total: usize) -> usize {
        if total == 0 || self.is_spider_stock_row() {
            return 0;
        }
        let max_layers = total.min(6);
        self.waiting(total)
            .saturating_mul(max_layers)
            .div_ceil(total)
    }

    /// Where the `rank`-th of `total` cards is drawn, leaving from `origin`.
    pub fn place(self, origin: Rect, rank: usize, total: usize, rect: Rect) -> Dealt {
        let Some(time) = self.time else {
            return Dealt::Landed;
        };
        let delay = Self::delay(rank, total);
        use cardkit::animation::{Animation, Flight};
        // Dealt cards keep the destination size from the moment they leave.
        let from = Rect::new(origin.x, origin.y, rect.w, rect.h);
        let frame = Flight::new(from.into(), rect.into(), Self::flight().into())
            .with_easing(cardkit::ease_out_cubic)
            .sample((time - delay).into());
        if frame.linear == 0. {
            Dealt::Waiting
        } else if frame.linear == 1. {
            Dealt::Landed
        } else {
            Dealt::Flying(frame.bounds.into())
        }
    }
}

/// A press made while obsolete visual bounds are showing can only dismiss them.
#[derive(Default)]
pub struct DealPointer {
    suppress_left_until_release: bool,
}

impl DealPointer {
    /// Returns filtered (press, held, release) for the UI's only primary button.
    pub fn filter_left(
        &mut self,
        moving: bool,
        pressed: bool,
        held: bool,
        released: bool,
    ) -> (bool, bool, bool) {
        if moving && (pressed || held || released) {
            self.suppress_left_until_release = true;
        }
        if self.suppress_left_until_release {
            if released || !held {
                self.suppress_left_until_release = false;
            }
            return (false, false, false);
        }
        (pressed, held, released)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TARGET: Rect = Rect::new(220., 300., 86., 108.);
    const DECK: Rect = Rect::new(20., 20., 86., 108.);

    #[test]
    fn rank_is_row_by_row_across_the_columns() {
        let lens = [1, 2, 3];
        let ranks: Vec<_> = (0..3)
            .flat_map(|c| (0..lens[c]).map(move |i| (c, i)))
            .map(|(c, i)| (DealMotion::rank(&lens, c, i), c, i))
            .collect();
        let mut sorted = ranks.clone();
        sorted.sort();
        let order: Vec<_> = sorted.iter().map(|&(_, c, i)| (c, i)).collect();
        assert_eq!(order, [(0, 0), (1, 0), (2, 0), (1, 1), (2, 1), (2, 2)]);
        assert_eq!(
            sorted.iter().map(|r| r.0).collect::<Vec<_>>(),
            [0, 1, 2, 3, 4, 5]
        );
    }

    #[test]
    fn opening_source_shrinks_as_cards_leave_and_vanishes_before_last_landing() {
        let mut motion = DealMotion::default();
        const TOTAL: usize = 6;
        assert_eq!(motion.source_layers(TOTAL), 0);
        motion.begin(false);
        assert_eq!(motion.source_layers(0), 0);
        assert_eq!(motion.waiting(TOTAL), TOTAL);
        assert_eq!(motion.source_layers(TOTAL), TOTAL);
        use solgame_app::clock::{FrameTicks, ManualClock};
        use std::time::Duration;
        let clock = ManualClock::default();
        let mut frames = FrameTicks::new(&clock);
        let mut previous = TOTAL;
        let mut saw_empty_source_with_flight = false;
        while motion.active() {
            clock.advance(Duration::from_millis(25));
            motion.advance(frames.next_frame().delta.as_secs_f32(), false);
            let waiting = (0..TOTAL)
                .filter(|&rank| motion.place(DECK, rank, TOTAL, TARGET) == Dealt::Waiting)
                .count();
            assert_eq!(motion.waiting(TOTAL), waiting);
            assert!(waiting <= previous);
            assert_eq!(motion.source_layers(TOTAL), waiting);
            saw_empty_source_with_flight |= waiting == 0
                && matches!(
                    motion.place(DECK, TOTAL - 1, TOTAL, TARGET),
                    Dealt::Flying(_)
                );
            previous = waiting;
        }
        assert!(saw_empty_source_with_flight);

        motion.begin_spider_stock_row(false);
        assert_eq!(
            motion.source_layers(TOTAL),
            0,
            "use the physical Spider stock"
        );
        motion.begin(true);
        assert_eq!(motion.source_layers(TOTAL), 0);
    }

    #[test]
    fn cards_leave_one_at_a_time_and_land_in_order() {
        let mut motion = DealMotion::default();
        motion.begin(false);
        let total = 28;
        assert_eq!(motion.place(DECK, 0, total, TARGET), Dealt::Waiting);
        motion.advance(0.05, false);
        assert!(matches!(
            motion.place(DECK, 0, total, TARGET),
            Dealt::Flying(_)
        ));
        assert_eq!(motion.place(DECK, 27, total, TARGET), Dealt::Waiting);
        for _ in 0..30 {
            motion.advance(0.04, false);
        }
        assert!(!motion.active());
        assert_eq!(motion.place(DECK, 27, total, TARGET), Dealt::Landed);
    }

    #[test]
    fn a_flying_card_travels_from_the_deck_to_its_place() {
        let mut motion = DealMotion::default();
        motion.begin(false);
        motion.advance(0.04, false);
        let Dealt::Flying(early) = motion.place(DECK, 0, 1, TARGET) else {
            panic!("expected a flight");
        };
        motion.advance(0.2, false);
        let Dealt::Flying(late) = motion.place(DECK, 0, 1, TARGET) else {
            panic!("expected a flight");
        };
        assert!(early.x < late.x && late.x <= TARGET.x);
        assert!(early.x >= DECK.x);
        assert_eq!((late.w, late.h), (TARGET.w, TARGET.h));
    }

    #[test]
    fn input_finishes_the_deal_at_once() {
        let mut motion = DealMotion::default();
        motion.begin(false);
        motion.advance(0.1, false);
        assert!(motion.active());
        motion.advance(0.0, true);
        assert!(!motion.active());
        assert_eq!(motion.place(DECK, 5, 28, TARGET), Dealt::Landed);
    }

    #[test]
    fn a_huge_first_frame_does_not_skip_the_animation() {
        let mut motion = DealMotion::default();
        motion.begin(false);
        motion.advance(3.0, false);
        assert!(motion.active());
        assert_eq!(motion.place(DECK, 27, 28, TARGET), Dealt::Waiting);
    }

    #[test]
    fn deal_duration_obeys_elapsed_time_at_irregular_frame_rates() {
        use crate::motion_speed::{set_for_test, Speed};
        use solgame_app::clock::{FrameTicks, ManualClock};
        use std::time::Duration;

        for speed in [Speed::Fast, Speed::Normal, Speed::Slow] {
            set_for_test(speed);
            for steps in [[16, 16, 16, 16], [100, 100, 100, 100], [250, 12, 180, 90]] {
                let mut motion = DealMotion::default();
                let clock = ManualClock::default();
                let mut frames = FrameTicks::new(&clock);
                motion.begin(false);
                // Zero/non-finite/negative frames cannot consume startup guard.
                for dt in [0., f32::NAN, f32::INFINITY, -1.] {
                    motion.advance(dt, false);
                }
                motion.advance(1e-5, false);
                clock.advance(Duration::from_secs(3));
                motion.advance(frames.next_frame().delta.as_secs_f32(), false);
                assert!(motion.active());

                let mut elapsed = DealMotion::MAX_STEP + 1e-5;
                assert!((motion.time.unwrap() - elapsed).abs() < 1e-6);
                for ms in steps.into_iter().cycle() {
                    let before = elapsed;
                    clock.advance(Duration::from_millis(ms));
                    let dt = frames.next_frame().delta.as_secs_f32();
                    elapsed += dt;
                    motion.advance(dt, false);
                    if !motion.active() {
                        assert!(before < DealMotion::duration());
                        assert!(elapsed >= DealMotion::duration());
                        assert!(elapsed < DealMotion::duration() + dt + 1e-5);
                        break;
                    }
                    assert!((motion.time.unwrap() - elapsed).abs() < 1e-5);
                }
            }
        }
        set_for_test(Speed::Normal);
    }

    #[test]
    fn reduced_motion_never_deals_even_after_replacement() {
        let mut motion = DealMotion::default();
        for _ in 0..2 {
            motion.begin(true);
            assert!(!motion.active());
            assert_eq!(motion.place(DECK, 0, 28, TARGET), Dealt::Landed);
        }
    }

    #[test]
    fn click_and_drag_start_during_motion_are_consumed_through_release() {
        let mut pointer = DealPointer::default();
        for (moving, press, held, release) in [
            (true, true, true, false),
            (false, false, true, false),
            (false, false, false, true),
        ] {
            assert_eq!(
                pointer.filter_left(moving, press, held, release),
                (false, false, false)
            );
        }
        assert_eq!(
            pointer.filter_left(false, true, true, false),
            (true, true, false)
        );
        assert_eq!(
            pointer.filter_left(false, false, false, true),
            (false, false, true)
        );
    }

    #[test]
    fn same_frame_edges_and_keyboard_settle_use_pre_input_motion_state() {
        let mut pointer = DealPointer::default();
        let mut motion = DealMotion::default();
        motion.begin(false);
        let before_input = motion.active();
        motion.advance(0.0, true); // keyboard can still dispatch normally this frame
        assert!(!motion.active());
        assert_eq!(
            pointer.filter_left(before_input, true, false, true),
            (false, false, false)
        );
        assert_eq!(
            pointer.filter_left(false, true, true, false),
            (true, true, false)
        );
    }

    #[test]
    fn animation_speed_stretches_or_skips_the_deal_but_never_beats_reduced_motion() {
        use crate::motion_speed::{set_for_test, Speed};
        let frames_until_done = |speed: Speed| {
            set_for_test(speed);
            let mut motion = DealMotion::default();
            motion.begin(false);
            let mut frames = 0;
            while motion.active() {
                motion.advance(0.05, false);
                frames += 1;
            }
            frames
        };
        let (fast, normal, slow) = (
            frames_until_done(Speed::Fast),
            frames_until_done(Speed::Normal),
            frames_until_done(Speed::Slow),
        );
        assert!(fast < normal && normal < slow, "{fast} {normal} {slow}");
        assert_eq!(frames_until_done(Speed::Instant), 0);
        set_for_test(Speed::Slow);
        let mut motion = DealMotion::default();
        motion.begin(true);
        assert!(!motion.active(), "reduced motion still wins");
    }
}
