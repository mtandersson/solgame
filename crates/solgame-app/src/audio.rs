//! Optional sound effects, driven by what the board shows rather than by rules.
#![cfg_attr(not(feature = "sound"), allow(dead_code))]
//!
//! Cues are decided from card movement observed by `card_flight` (plus the
//! win and stuck notices), so every variant sounds the same way. Sound is off
//! by default, rate-limited so autoplay never turns into noise, and silent
//! (with one log line) when no audio device or backend exists. Samples are
//! synthesised at startup from the formulas below, so there are no audio
//! assets to license.
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    Deal,
    Place,
    Flip,
    Invalid,
    Win,
    Stuck,
}

const ALL: [Cue; 6] = [
    Cue::Deal,
    Cue::Place,
    Cue::Flip,
    Cue::Invalid,
    Cue::Win,
    Cue::Stuck,
];

/// What one board pass saw, reduced to counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Cards that appeared on a freshly reset board.
    pub dealt: u32,
    /// Resting cards that moved on their own (click, undo, autoplay).
    pub moved: u32,
    /// Dragged cards that settled somewhere new.
    pub dropped: u32,
    /// Dragged cards that went back where they started.
    pub refused: u32,
    /// Face-down slots that turned face up.
    pub flipped: u32,
}

/// Pick the single cue a pass deserves. One sound per pass keeps chains of
/// automatic moves from stacking into a burst.
pub fn plan(t: Tally) -> Option<Cue> {
    if t.dealt >= 8 {
        Some(Cue::Deal)
    } else if t.moved + t.dropped > 0 {
        Some(Cue::Place)
    } else if t.refused > 0 {
        Some(Cue::Invalid)
    } else if t.flipped > 0 {
        Some(Cue::Flip)
    } else {
        None
    }
}

/// Minimum spacing so rapid sequences stay readable.
const MIN_GAP: f64 = 0.07;

#[derive(Default)]
pub struct Limiter {
    last: Option<(f64, Cue)>,
}

impl Limiter {
    /// Win and stuck always play; everything else waits `MIN_GAP`.
    pub fn allow(&mut self, cue: Cue, now: f64) -> bool {
        let urgent = matches!(cue, Cue::Win | Cue::Stuck);
        if !urgent
            && self
                .last
                .is_some_and(|(at, _)| now - at < MIN_GAP && now >= at)
        {
            return false;
        }
        self.last = Some((now, cue));
        true
    }
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static VOLUME: AtomicU8 = AtomicU8::new(DEFAULT_VOLUME);
pub const DEFAULT_VOLUME: u8 = 70;
/// Volume steps offered in Options.
pub const VOLUMES: [u8; 3] = [35, 70, 100];

/// Publish the saved settings for the player to read.
pub fn configure(enabled: bool, volume: u8) {
    ENABLED.store(enabled, Ordering::Relaxed);
    VOLUME.store(volume.min(100), Ordering::Relaxed);
}

pub fn next_volume(volume: u8) -> u8 {
    let i = VOLUMES
        .iter()
        .position(|&v| v == volume)
        .map_or(0, |i| i + 1);
    VOLUMES[i % VOLUMES.len()]
}

pub fn volume_label(volume: u8) -> &'static str {
    match volume {
        0..=49 => "Low",
        50..=84 => "Medium",
        _ => "High",
    }
}

/// Play `cue` if sound is enabled and the limiter allows it.
pub fn play(cue: Cue, now: f64) {
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    PLAYER.with(|player| player.borrow_mut().play(cue, now));
}

thread_local! {
    static PLAYER: RefCell<Player> = RefCell::new(Player::default());
}

#[derive(Default)]
struct Player {
    limiter: Limiter,
    backend: Backend,
}

impl Player {
    fn play(&mut self, cue: Cue, now: f64) {
        if self.limiter.allow(cue, now) {
            self.backend
                .play(cue, f32::from(VOLUME.load(Ordering::Relaxed)) / 100.);
        }
    }
}

#[cfg(feature = "sound")]
mod backend {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    pub enum Backend {
        #[default]
        Idle,
        Ready(quad_snd::AudioContext, HashMap<Cue, quad_snd::Sound>),
        Unavailable,
    }

    /// Without a sound card, quad-snd's mixer thread dies and every later call
    /// prints a line, so look for one before starting it.
    fn device_present() -> bool {
        if cfg!(target_os = "linux") {
            let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from);
            let socket = |name: &str| runtime.as_ref().is_some_and(|dir| dir.join(name).exists());
            std::path::Path::new("/dev/snd").exists()
                || socket("pipewire-0")
                || socket("pulse/native")
        } else {
            true
        }
    }

    impl Backend {
        pub fn play(&mut self, cue: Cue, volume: f32) {
            if matches!(self, Backend::Idle) {
                *self = Self::start();
            }
            if let Backend::Ready(context, sounds) = self {
                if let Some(sound) = sounds.get(&cue) {
                    sound.play(
                        context,
                        quad_snd::PlaySoundParams {
                            looped: false,
                            volume,
                        },
                    );
                }
            }
        }

        fn start() -> Self {
            if !device_present() {
                eprintln!("Sound is on but no audio device was found; staying silent.");
                return Backend::Unavailable;
            }
            let context = quad_snd::AudioContext::new();
            let sounds = ALL
                .into_iter()
                .map(|cue| (cue, quad_snd::Sound::load(&context, &super::wav(cue))))
                .collect();
            Backend::Ready(context, sounds)
        }
    }
}

#[cfg(not(feature = "sound"))]
mod backend {
    use super::*;

    #[derive(Default)]
    pub struct Backend(bool);

    impl Backend {
        pub fn play(&mut self, _cue: Cue, _volume: f32) {
            if !std::mem::replace(&mut self.0, true) {
                eprintln!("Sound is on but this build has no audio support (feature `sound`).");
            }
        }
    }
}

use backend::Backend;

const RATE: u32 = 44_100;

/// One note: a decaying sine with an optional pitch glide.
fn tone(out: &mut Vec<f32>, start: f32, secs: f32, from: f32, to: f32, gain: f32) {
    let first = (start * RATE as f32) as usize;
    let count = (secs * RATE as f32) as usize;
    if out.len() < first + count {
        out.resize(first + count, 0.);
    }
    let mut phase = 0.0f32;
    for n in 0..count {
        let t = n as f32 / count as f32;
        let freq = from + (to - from) * t;
        phase += std::f32::consts::TAU * freq / RATE as f32;
        let envelope = (1. - t).powi(2) * (n as f32 / 40.).min(1.);
        out[first + n] += phase.sin() * envelope * gain;
    }
}

/// A short burst of filtered noise, for card-on-felt sounds.
fn burst(out: &mut Vec<f32>, start: f32, secs: f32, seed: u32, gain: f32, brightness: f32) {
    let first = (start * RATE as f32) as usize;
    let count = (secs * RATE as f32) as usize;
    if out.len() < first + count {
        out.resize(first + count, 0.);
    }
    let (mut state, mut low) = (seed.max(1), 0.0f32);
    for n in 0..count {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = (state >> 8) as f32 / (1u32 << 23) as f32 - 1.;
        low += (white - low) * brightness;
        let t = n as f32 / count as f32;
        out[first + n] += low * (1. - t).powi(3) * gain;
    }
}

/// Mono 16-bit PCM, 44.1 kHz, as WAV bytes.
pub fn wav(cue: Cue) -> Vec<u8> {
    let mut s = Vec::new();
    match cue {
        Cue::Place => {
            burst(&mut s, 0., 0.06, 7, 0.9, 0.18);
            tone(&mut s, 0., 0.07, 190., 120., 0.45);
        }
        Cue::Flip => {
            burst(&mut s, 0., 0.07, 11, 0.7, 0.55);
            tone(&mut s, 0.01, 0.05, 900., 600., 0.12);
        }
        Cue::Deal => {
            for i in 0..4 {
                let at = i as f32 * 0.055;
                burst(&mut s, at, 0.05, 3 + i, 0.8, 0.3);
                tone(&mut s, at, 0.05, 200. + 20. * i as f32, 140., 0.3);
            }
        }
        Cue::Invalid => {
            tone(&mut s, 0., 0.14, 150., 110., 0.5);
            tone(&mut s, 0., 0.14, 158., 118., 0.3);
        }
        Cue::Win => {
            for (i, f) in [523.25, 659.25, 783.99, 1046.5].into_iter().enumerate() {
                tone(&mut s, i as f32 * 0.11, 0.45, f, f, 0.3);
            }
        }
        Cue::Stuck => {
            tone(&mut s, 0., 0.2, 392., 392., 0.35);
            tone(&mut s, 0.16, 0.3, 294., 294., 0.35);
        }
    }
    let data: Vec<u8> = s
        .iter()
        .flat_map(|&v| ((v.clamp(-1., 1.) * 0.8 * i16::MAX as f32) as i16).to_le_bytes())
        .collect();
    let mut out = Vec::with_capacity(44 + data.len());
    out.extend(b"RIFF");
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes()); // PCM
    out.extend(1u16.to_le_bytes()); // mono
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cue_renders_a_valid_nonsilent_wav() {
        for cue in ALL {
            let bytes = wav(cue);
            assert_eq!(&bytes[..4], b"RIFF");
            let len = u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize;
            assert_eq!(bytes.len(), 44 + len);
            assert!(len > 2000, "{cue:?} is too short");
            assert!(bytes[44..].iter().any(|&b| b != 0), "{cue:?} is silent");
        }
    }

    #[test]
    fn one_cue_per_pass_with_deal_and_invalid_taking_their_places() {
        let t = Tally::default();
        assert_eq!(plan(t), None);
        assert_eq!(
            plan(Tally {
                dealt: 52,
                moved: 3,
                ..t
            }),
            Some(Cue::Deal)
        );
        assert_eq!(plan(Tally { dealt: 2, ..t }), None);
        assert_eq!(
            plan(Tally {
                moved: 4,
                flipped: 1,
                ..t
            }),
            Some(Cue::Place)
        );
        assert_eq!(plan(Tally { dropped: 1, ..t }), Some(Cue::Place));
        assert_eq!(plan(Tally { refused: 1, ..t }), Some(Cue::Invalid));
        assert_eq!(plan(Tally { flipped: 1, ..t }), Some(Cue::Flip));
    }

    #[test]
    fn rapid_cues_are_rate_limited_but_win_and_stuck_always_play() {
        let mut l = Limiter::default();
        assert!(l.allow(Cue::Place, 1.0));
        assert!(!l.allow(Cue::Place, 1.03));
        assert!(!l.allow(Cue::Flip, 1.06));
        assert!(l.allow(Cue::Place, 1.08));
        assert!(l.allow(Cue::Win, 1.09));
        assert!(l.allow(Cue::Stuck, 1.09));
    }

    #[test]
    fn volume_cycles_through_the_steps_and_defaults_are_silent() {
        assert_eq!(next_volume(35), 70);
        assert_eq!(next_volume(100), 35);
        assert_eq!(next_volume(42), 35);
        assert_eq!(volume_label(35), "Low");
        assert_eq!(volume_label(DEFAULT_VOLUME), "Medium");
        assert!(!ENABLED.load(Ordering::Relaxed));
        // Playing while disabled must neither start a backend nor panic.
        play(Cue::Win, 0.);
    }
}
