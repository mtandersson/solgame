//! One sample per UI frame, shared by nested input and drawing code.
//! Work budgets must keep reading a live clock while a frame is in progress.
use solgame_app::clock::{FrameTicks, FrameTime};
use std::{cell::Cell, time::Duration};

thread_local! {
    static FRAME: Cell<FrameTime> = const { Cell::new(FrameTime {
        now: Duration::ZERO, delta: Duration::ZERO,
    }) };
}

pub(super) fn begin(ticks: &mut FrameTicks<'_>) -> FrameTime {
    #[cfg(not(target_arch = "wasm32"))]
    crate::frame_pacing::limit_offscreen();
    let frame = ticks.next_frame();
    FRAME.set(frame);
    frame
}

pub(crate) fn seconds() -> f64 {
    FRAME.get().now.as_secs_f64()
}

pub(crate) fn delta() -> f32 {
    FRAME.get().delta.as_secs_f32()
}

#[test]
fn nested_effects_keep_the_same_time_until_the_next_frame() {
    use solgame_app::clock::ManualClock;
    let clock = ManualClock::default();
    clock.advance(Duration::from_secs(8));
    let mut ticks = FrameTicks::new(&clock);
    begin(&mut ticks);
    clock.advance(Duration::from_millis(250));
    assert_eq!((seconds(), delta()), (8., 0.));
    begin(&mut ticks);
    assert_eq!((seconds(), delta()), (8.25, 0.25));
}
