//! Optional sound effects. On Linux, ALSA playback runs on a single worker, never
//! the UI thread. In the browser the page plays the same samples.
use crate::appearance::{atomic_save, user_config};
use solgame_app::{
    feedback::{self, Cue},
    history::AttemptId,
    platform::Instant,
};
use std::{io, time::Duration};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::mpsc::{sync_channel, SyncSender},
};

const RATE: usize = 24000;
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
        let path =
            user_config("sound.conf").ok_or_else(|| io::Error::other("no config directory"))?;
        solgame_app::files::create_dir_all(path.parent().unwrap())?;
        atomic_save(&path, self.encode().as_bytes())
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

fn samples(cue: Cue, volume: u8) -> Vec<u8> {
    let (notes, ms): (&[f32], usize) = match cue {
        Cue::Deal => (&[330., 440., 554.], 36),
        Cue::Place => (&[290.], 48),
        Cue::Flip => (&[480., 720.], 35),
        Cue::Invalid => (&[175., 130.], 55),
        Cue::Complete => (&[523., 784.], 85),
        Cue::Win => (&[523., 659., 784., 1047.], 105),
        Cue::Stuck => (&[330., 247., 196.], 92),
    };
    let len = ms * RATE / 1000;
    let mut pcm = Vec::with_capacity(notes.len() * len * 2);
    for freq in notes {
        for i in 0..len {
            let phase = std::f32::consts::TAU * freq * i as f32 / RATE as f32;
            let envelope = (i as f32 / 72.).min(1.) * (1. - i as f32 / len as f32).powi(2);
            let value = (phase.sin() + 0.18 * (2. * phase).sin()) * envelope * volume as f32 * 110.;
            pcm.extend_from_slice(&(value as i16).to_le_bytes());
        }
    }
    pcm
}

#[cfg(not(target_arch = "wasm32"))]
fn play(cue: Cue, volume: u8) -> io::Result<()> {
    let mut child = Command::new("aplay")
        .args([
            "-q",
            "-t",
            "raw",
            "-f",
            "S16_LE",
            "-r",
            &RATE.to_string(),
            "-c",
            "1",
            "--buffer-time=40000",
        ])
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let result = child.stdin.take().unwrap().write_all(&samples(cue, volume));
    let status = child.wait()?;
    result?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("ALSA playback unavailable"))
    }
}

#[derive(Default)]
pub struct Player {
    #[cfg(not(target_arch = "wasm32"))]
    sender: Option<SyncSender<(Cue, u8)>>,
    last: Option<Instant>,
    previous: Option<(AttemptId, usize, bool)>,
}
impl Player {
    pub fn load() -> Self {
        let settings = user_config("sound.conf")
            .and_then(|p| solgame_app::files::read_to_string(p).ok())
            .map(|s| Settings::parse(&s))
            .unwrap_or_default();
        OPTIONS.set(settings);
        Self::default()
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
        if !s.enabled {
            return;
        }
        let important = matches!(cue, Cue::Win | Cue::Stuck | Cue::Complete);
        if !important && self.last.is_some_and(|t| t.elapsed() < LIMIT) {
            return;
        }
        if self.send(cue, s.volume) {
            self.last = Some(Instant::now());
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn send(&mut self, cue: Cue, volume: u8) -> bool {
        solgame_app::platform::play(&samples(cue, volume), RATE as u32);
        true
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn send(&mut self, cue: Cue, volume: u8) -> bool {
        let sender = self.sender.get_or_insert_with(|| {
            let (tx, rx) = sync_channel(1);
            std::thread::spawn(move || {
                for (cue, volume) in rx {
                    if let Err(e) = play(cue, volume) {
                        eprintln!("Sound disabled for this session: {e}");
                        break;
                    }
                }
            });
            tx
        });
        sender.try_send((cue, volume)).is_ok()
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
    #[test]
    fn fast_moves_are_limited_but_wins_can_follow_immediately() {
        let (sender, rx) = sync_channel(1);
        let mut player = Player {
            sender: Some(sender),
            ..Player::default()
        };
        player.emit(Cue::Deal);
        assert!(rx.try_recv().is_err());
        OPTIONS.set(Settings {
            enabled: true,
            volume: 25,
        });
        player.emit(Cue::Place);
        assert_eq!(rx.try_recv().unwrap(), (Cue::Place, 25));
        player.emit(Cue::Flip);
        assert!(rx.try_recv().is_err());
        player.emit(Cue::Win);
        assert_eq!(rx.try_recv().unwrap(), (Cue::Win, 25));
        OPTIONS.set(Settings::default());
    }

    #[test]
    fn effects_are_short_distinct_and_bounded() {
        let mut effects = std::collections::HashSet::new();
        for cue in [
            Cue::Deal,
            Cue::Flip,
            Cue::Place,
            Cue::Invalid,
            Cue::Complete,
            Cue::Win,
            Cue::Stuck,
        ] {
            let pcm = samples(cue, 100);
            assert!(pcm.len() < RATE);
            assert!(pcm.iter().any(|&v| v != 0));
            assert!(effects.insert(pcm));
            assert!(samples(cue, 0).iter().all(|&v| v == 0));
        }
    }
}
