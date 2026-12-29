//! Conservative desktop-only pacing for an otherwise quiet playing board.
//!
//! This is not a blocking/event-driven window loop. Miniquad's current native
//! event waits are backend-specific and may not wake for a Rust timer request.
//! Keep polling at a bounded interval so clock text, OS events, asynchronous
//! artwork and clipboard responses continue to settle. Active gestures,
//! animation and other UI screens run at the ordinary unrestricted cadence.
use std::time::Duration;

const IDLE_INTERVAL: Duration = Duration::from_millis(80);
/// A window shown in a terminal is read about 30 times a second, and nothing
/// else holds its frames back. Keys are held there for longer than a frame.
const OFFSCREEN_INTERVAL: Duration = Duration::from_millis(33);
const ACTIVE_GRACE: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Default)]
pub(super) struct Activity {
    pub input: bool,
    pub geometry: bool,
    pub motion: bool,
    pub automatic: bool,
    pub modal: bool,
    pub resources: bool,
}
impl Activity {
    fn busy(self) -> bool {
        self.input || self.geometry || self.motion || self.automatic || self.modal || self.resources
    }
}

/// The same monotonic UI clock as the game frame, but only for presentation.
/// Never change FrameTicks, gameplay elapsed time or the speed of an effect.
#[derive(Default)]
pub(super) struct QuietBoard {
    quiet_since: Option<Duration>,
    previous: Option<Duration>,
}
impl QuietBoard {
    /// A frame with any work that might animate, respond or change layout
    /// runs immediately. A short grace protects transitions and brief input.
    pub(super) fn idle(&mut self, now: Duration, activity: Activity) -> bool {
        // A modal/other screen may have dispatched many frames outside this
        // policy. Returning to the playing board is a fresh transition.
        let gap = self
            .previous
            .replace(now)
            .is_none_or(|last| now < last || now.saturating_sub(last) > IDLE_INTERVAL * 2);
        if activity.busy() || gap {
            self.quiet_since = None;
            return false;
        }
        let since = *self.quiet_since.get_or_insert(now);
        now.saturating_sub(since) >= ACTIVE_GRACE
    }
}

/// Include work already done in this UI frame, not an extra fixed sleep.
/// Ordinary frame presentation (including vsync) is left to Macroquad.
fn remaining(work: Duration) -> Duration {
    IDLE_INTERVAL.saturating_sub(work)
}

/// The last thing in a frame of any screen, for a window shown in a terminal.
pub(super) fn limit_offscreen() {
    if solgame_app::platform::offscreen_child() {
        thread_local! {
            static NEXT: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
        }
        let now = std::time::Instant::now();
        let next = NEXT.get().unwrap_or(now);
        std::thread::sleep(next.saturating_duration_since(now));
        NEXT.set(Some(next.max(now) + OFFSCREEN_INTERVAL));
    }
}

/// This module is compiled only for the native window. Browser animation
/// frames stay unchanged. Pressing during sleep adds at most 80ms of
/// scheduled waiting (excluding OS scheduling delays and render work).
pub(super) fn wait(idle: bool, work: Duration) {
    if idle && !solgame_app::platform::offscreen_child() {
        let delay = remaining(work);
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }
    fn settled(pacer: &mut QuietBoard) {
        for n in (0..=400).step_by(40) {
            pacer.idle(ms(n), Activity::default());
        }
        assert!(pacer.idle(ms(440), Activity::default()));
    }

    #[test]
    fn only_a_sustained_quiet_board_enters_idle_pacing() {
        let mut pacer = QuietBoard::default();
        assert!(!pacer.idle(ms(0), Activity::default()));
        for now in [40, 100, 160, 220, 280] {
            assert!(!pacer.idle(ms(now), Activity::default()));
        }
        assert!(pacer.idle(ms(300), Activity::default()));
        assert!(pacer.idle(ms(380), Activity::default()));
    }

    #[test]
    fn every_activity_wakes_immediately_and_resets_the_quiet_grace() {
        for busy in [
            Activity {
                input: true,
                ..Activity::default()
            },
            Activity {
                geometry: true,
                ..Activity::default()
            },
            Activity {
                motion: true,
                ..Activity::default()
            },
            Activity {
                automatic: true,
                ..Activity::default()
            },
            Activity {
                modal: true,
                ..Activity::default()
            },
            Activity {
                resources: true,
                ..Activity::default()
            },
        ] {
            let mut pacer = QuietBoard::default();
            settled(&mut pacer);
            assert!(!pacer.idle(ms(480), busy));
            assert!(!pacer.idle(ms(520), Activity::default()));
        }
    }

    #[test]
    fn modal_gap_and_clock_reversal_resume_unrestricted_cadence() {
        let mut pacer = QuietBoard::default();
        settled(&mut pacer);
        assert!(!pacer.idle(ms(1000), Activity::default()));
        assert!(!pacer.idle(ms(0), Activity::default()));
    }

    #[test]
    fn frame_work_is_subtracted_and_sleep_is_bounded() {
        assert_eq!(remaining(ms(0)), ms(80));
        assert_eq!(remaining(ms(27)), ms(53));
        assert_eq!(remaining(ms(80)), Duration::ZERO);
        assert_eq!(remaining(ms(120)), Duration::ZERO);
    }
}
