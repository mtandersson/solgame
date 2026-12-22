//! Shared timing and pause state; each controller supplies its own validated move.

const DELAY: f64 = 0.22;

#[derive(Default)]
pub struct AutoPacing {
    pub(crate) enabled: bool,
    after: f64,
    interrupted: bool,
    stalled_at: Option<usize>,
}

impl AutoPacing {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn inherit(&mut self, running: &mut bool, choice: bool, new_deal: bool) {
        *self = Self {
            enabled: choice,
            ..Self::default()
        };
        *running = choice && new_deal;
    }

    /// Manual gestures resume automatically after input releases the board.
    pub fn interrupt(&mut self, running: &mut bool) {
        self.interrupted |= *running;
        *running = false;
    }

    /// Start an enabled but paused Auto again, after the usual delay.
    pub fn resume(&mut self, running: &mut bool) {
        if self.enabled {
            self.interrupted = true;
            *running = false;
        }
    }

    /// Undo, redo, Finish and terminal boards can pause explicitly.
    pub fn pause(&mut self, running: &mut bool) {
        *running = false;
        self.interrupted = false;
    }

    pub fn clear_stall(&mut self) {
        self.stalled_at = None;
    }

    pub fn stalled(&self, moves: usize) -> bool {
        self.stalled_at == Some(moves)
    }

    pub fn stall(&mut self, moves: usize) {
        self.stalled_at = Some(moves);
    }

    /// At most one attempt per elapsed interval: never catch up missed ticks.
    pub fn ready(&mut self, running: &mut bool, now: f64, blocked: bool, won: bool) -> bool {
        if blocked {
            self.after = now + DELAY;
            return false;
        }
        if self.enabled && !*running && self.interrupted && !won {
            self.interrupted = false;
            *running = true;
            self.after = now + DELAY;
        } else if *running && now >= self.after {
            self.after = now + DELAY;
            return true;
        }
        false
    }
}
