//! Select and pace presentation cues independently of the playback device.
use crate::appearance::{save_config, user_config};
use solgame_app::{
    audio::{Audio, SystemAudio},
    clock::Clock,
    feedback::{self, Cue},
    history::AttemptId,
};
use std::{io, sync::Arc, time::Duration};

const LIMIT: Duration = Duration::from_millis(115);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Settings {
    enabled: bool,
    volume: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            volume: 50,
        }
    }
}
impl Settings {
    fn parse(s: &str) -> Self {
        let mut settings = Self::default();
        for line in s.lines() {
            if line == "enabled=true" {
                settings.enabled = true;
            }
            if let Some(v) = line
                .strip_prefix("volume=")
                .and_then(|v| v.parse().ok())
                .filter(|v| matches!(v, 25 | 50 | 75 | 100))
            {
                settings.volume = v;
            }
        }
        settings
    }
    fn encode(self) -> String {
        format!("enabled={}\nvolume={}\n", self.enabled, self.volume)
    }
    fn save(self) -> io::Result<()> {
        save_config("sound.conf", &self.encode())
    }
}
thread_local! {static OPTIONS:std::cell::Cell<Settings>=std::cell::Cell::new(Settings::default());}
pub fn enabled() -> bool {
    OPTIONS.get().enabled
}
pub fn label(volume: bool) -> &'static str {
    let s = OPTIONS.get();
    if volume {
        match s.volume {
            25 => "Volume: 25%",
            50 => "Volume: 50%",
            75 => "Volume: 75%",
            _ => "Volume: 100%",
        }
    } else if s.enabled {
        "Sound: On"
    } else {
        "Sound: Off"
    }
}

pub struct Player<A = SystemAudio> {
    output: A,
    clock: Arc<dyn Clock>,
    last: Option<Duration>,
    previous: Option<(AttemptId, usize, bool)>,
}

impl Player {
    pub fn load(clock: Arc<dyn Clock>) -> Self {
        let settings = user_config("sound.conf")
            .and_then(|p| solgame_app::files::read_to_string(p).ok())
            .map(|s| Settings::parse(&s))
            .unwrap_or_default();
        OPTIONS.set(settings);
        Self::new(SystemAudio::default(), clock)
    }
}

impl<A: Audio> Player<A> {
    fn new(output: A, clock: Arc<dyn Clock>) -> Self {
        Self {
            output,
            clock,
            last: None,
            previous: None,
        }
    }

    pub fn change(&mut self, volume: bool) {
        let mut settings = OPTIONS.get();
        if volume {
            settings.volume = settings.volume % 100 + 25;
        } else {
            settings.enabled = !settings.enabled;
        }
        OPTIONS.set(settings);
        if let Err(e) = settings.save() {
            eprintln!("Could not save audio preferences: {e}");
        }
        self.emit(Cue::Flip);
    }
    fn emit(&mut self, cue: Cue) {
        let s = OPTIONS.get();
        if !s.enabled || solgame_app::platform::offscreen_child() {
            return;
        }
        let important = matches!(cue, Cue::Win | Cue::Stuck | Cue::Complete);
        let now = self.clock.now();
        if !important
            && self
                .last
                .is_some_and(|last| now.saturating_sub(last) < LIMIT)
        {
            return;
        }
        if self.output.try_play(cue, s.volume) {
            self.last = Some(now);
        }
    }

    pub(crate) fn remember(&mut self, attempt: AttemptId, moves: usize, stuck: bool) {
        self.previous = Some((attempt, moves, stuck));
    }
    pub fn observe(&mut self, attempt: AttemptId, moves: usize, stuck: bool, won: bool) {
        let feedback = feedback::take();
        let old = self.previous.replace((attempt, moves, stuck));
        let cue = match old {
            Some((prev, count, was_stuck)) if prev == attempt => {
                if won && moves > count {
                    Some(Cue::Win)
                } else if stuck && !was_stuck {
                    Some(Cue::Stuck)
                } else if moves > count {
                    Some(feedback.unwrap_or(Cue::Place))
                } else if moves == count && feedback == Some(Cue::Invalid) {
                    feedback
                } else {
                    None
                }
            }
            _ if stuck => Some(Cue::Stuck),
            _ => Some(Cue::Deal),
        };
        if let Some(cue) = cue {
            self.emit(cue);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn muted_by_default_and_independent_volume() {
        assert!(!Settings::parse("").enabled);
        for volume in [25, 50, 75, 100] {
            let s = Settings {
                enabled: true,
                volume,
            };
            assert_eq!(Settings::parse(&s.encode()), s);
        }
        assert_eq!(Settings::parse("volume=255").volume, 50);
    }

    #[derive(Default)]
    struct MemoryAudio {
        played: Vec<(Cue, u8)>,
        busy: bool,
    }

    impl Audio for MemoryAudio {
        fn try_play(&mut self, cue: Cue, volume: u8) -> bool {
            if self.busy {
                return false;
            }
            self.played.push((cue, volume));
            true
        }
    }

    #[test]
    fn fast_moves_are_limited_but_wins_can_follow_immediately() {
        let clock = Arc::new(solgame_app::clock::ManualClock::default());
        let mut player = Player::new(MemoryAudio::default(), clock.clone());
        player.emit(Cue::Deal);
        assert!(player.output.played.is_empty());
        OPTIONS.set(Settings {
            enabled: true,
            volume: 25,
        });
        player.emit(Cue::Place);
        clock.advance(Duration::from_millis(114));
        player.emit(Cue::Flip);
        assert_eq!(player.output.played, [(Cue::Place, 25)]);
        clock.advance(Duration::from_millis(1));
        player.emit(Cue::Flip);
        player.emit(Cue::Win);
        assert_eq!(
            player.output.played,
            [(Cue::Place, 25), (Cue::Flip, 25), (Cue::Win, 25)]
        );
        OPTIONS.set(Settings::default());
    }

    #[test]
    fn busy_output_does_not_consume_the_next_move() {
        let mut player = Player::new(
            MemoryAudio::default(),
            Arc::new(solgame_app::clock::ManualClock::default()),
        );
        OPTIONS.set(Settings {
            enabled: true,
            volume: 75,
        });
        let id = AttemptId::new();
        player.output.busy = true;
        player.observe(id, 0, false, false);
        player.output.busy = false;
        player.observe(id, 1, false, false);
        player.observe(id, 1, true, false);
        player.observe(id, 1, true, false);
        assert_eq!(player.output.played, [(Cue::Place, 75), (Cue::Stuck, 75)]);
        OPTIONS.set(Settings::default());
    }
}
