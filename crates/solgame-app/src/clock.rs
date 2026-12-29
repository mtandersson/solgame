//! Monotonic time for gameplay and animation. Only elapsed durations belong
//! in saves; dates and attempt IDs still use the platform wall clock.
use crate::platform::Instant;
use std::sync::{OnceLock, PoisonError};
use std::time::Duration;

/// An elapsed timestamp with an unspecified origin. Values from one clock
/// must not decrease; only compare timestamps returned by the same clock.
pub trait Clock: Send + Sync {
    fn now(&self) -> Duration;
}

/// A process-wide epoch shared by all hosts, including the browser.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        static ORIGIN: OnceLock<Instant> = OnceLock::new();
        ORIGIN.get_or_init(Instant::now).elapsed()
    }
}

/// Samples one instant per frame. Delta belongs to the interval since the
/// previous sample, even if a modal discarded that frame's animation time.
pub struct FrameTicks<'a> {
    clock: &'a dyn Clock,
    previous: Duration,
}

/// Elapsed time in the clock's domain, before applying focus or motion settings.
#[derive(Clone, Copy, Debug)]
pub struct FrameTime {
    pub now: Duration,
    pub delta: Duration,
}

impl<'a> FrameTicks<'a> {
    pub fn new(clock: &'a dyn Clock) -> Self {
        Self {
            clock,
            previous: clock.now(),
        }
    }

    /// The absolute animation timestamp and the unscaled elapsed frame time.
    pub fn next_frame(&mut self) -> FrameTime {
        let now = self.clock.now();
        let delta = now.saturating_sub(self.previous);
        self.previous = now;
        FrameTime { now, delta }
    }
}

/// A clock for headless hosts and deterministic tests. Starts at zero and
/// advances only when its owner asks it to, independently of other clocks.
#[derive(Default)]
pub struct ManualClock(std::sync::Mutex<Duration>);

impl ManualClock {
    pub fn advance(&self, by: Duration) {
        let mut time = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        *time = time.saturating_add(by);
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Duration {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discarded_frames_and_late_clock_origin_do_not_jump_the_next_animation() {
        let clock = ManualClock::default();
        clock.advance(Duration::from_secs(41));
        let mut frames = FrameTicks::new(&clock);
        let first = frames.next_frame();
        assert_eq!(
            (first.now, first.delta),
            (Duration::from_secs(41), Duration::ZERO)
        );

        // The modal received the frame, but did not advance the underlying board.
        clock.advance(Duration::from_secs(9));
        let discarded = frames.next_frame();
        assert_eq!(discarded.delta, Duration::from_secs(9));
        clock.advance(Duration::from_millis(18));
        let resumed = frames.next_frame();
        assert_eq!(resumed.now, Duration::from_millis(50_018));
        assert_eq!(resumed.delta, Duration::from_millis(18));
    }
}
