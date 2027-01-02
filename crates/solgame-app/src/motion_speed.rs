//! Player-chosen animation speed (#498): how long card glides, turns, deals
//! and foundation pulses take (the win celebration is not included). Purely visual - rules and the clock never
//! read it, and Auto only does in Clock, which it plays through - and reduced motion still wins over any speed.
use crate::appearance::{atomic_save, read_choice, user_config};
use std::{cell::Cell, io, path::Path};

use cardkit::animation::MotionSettings;
pub use cardkit::animation::Speed;

const ALL: [Speed; 4] = [Speed::Instant, Speed::Fast, Speed::Normal, Speed::Slow];

pub fn settings(reduced: bool) -> MotionSettings {
    MotionSettings {
        speed: current(),
        reduced,
    }
}

fn next(speed: Speed) -> Speed {
    let at = ALL.iter().position(|&s| s == speed).unwrap_or(2);
    ALL[(at + 1) % ALL.len()]
}

pub fn label(speed: Speed) -> &'static str {
    match speed {
        Speed::Instant => "Animation speed: Instant",
        Speed::Fast => "Animation speed: Fast",
        Speed::Normal => "Animation speed: Normal",
        Speed::Slow => "Animation speed: Slow",
    }
}

fn key(speed: Speed) -> &'static str {
    match speed {
        Speed::Instant => "instant",
        Speed::Fast => "fast",
        Speed::Normal => "normal",
        Speed::Slow => "slow",
    }
}

fn from_key(saved: &str) -> Option<Speed> {
    ALL.into_iter().find(|s| key(*s) == saved)
}

thread_local! {static SPEED: Cell<Speed> = const { Cell::new(Speed::Normal) };}

pub fn current() -> Speed {
    SPEED.get()
}

/// Tests only: each test thread has its own speed.
#[cfg(test)]
pub fn set_for_test(speed: Speed) {
    SPEED.set(speed);
}

/// `1.0` at Normal; `0.0` when animations are off.
pub fn scale() -> f32 {
    settings(false).scale()
}

/// Duration multiplier that is never zero, for dividing by. Instant disables
/// the animations before this is read.
pub fn stretch() -> f32 {
    scale().max(1e-3)
}

pub fn animated() -> bool {
    settings(false).animated()
}

const HEADER: &str = "solgame-speed-v1";

/// Read the saved speed at startup. A missing or unreadable file means Normal.
pub fn load() {
    if let Some(speed) = user_config("animation-speed.conf").and_then(|p| read(&p)) {
        SPEED.set(speed);
    }
}

/// Switch to the next speed and remember it. A failed save only warns: the
/// choice still applies to this session.
pub fn cycle() -> Speed {
    let speed = next(current());
    SPEED.set(speed);
    if let Some(path) = user_config("animation-speed.conf") {
        if let Err(error) = write(&path, speed) {
            eprintln!("Could not save the animation speed: {error}");
        }
    }
    speed
}

fn read(path: &Path) -> Option<Speed> {
    from_key(&read_choice(path, HEADER)?)
}

fn write(path: &Path, speed: Speed) -> io::Result<()> {
    atomic_save(path, format!("{HEADER}\n{}\n", key(speed)).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speeds_cycle_through_instant_to_slow_and_back() {
        let mut seen = vec![Speed::Instant];
        let mut speed = next(Speed::Instant);
        while speed != Speed::Instant {
            seen.push(speed);
            speed = next(speed);
        }
        assert_eq!(seen, ALL);
    }

    #[test]
    fn saved_speed_round_trips_and_garbage_means_normal() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-speed-{}", std::process::id()));
        let path = dir.join("animation-speed.conf");
        for speed in ALL {
            write(&path, speed)?;
            assert_eq!(read(&path), Some(speed));
        }
        std::fs::write(&path, "solgame-speed-v1\nwarp\n")?;
        assert_eq!(read(&path), None);
        std::fs::write(&path, "other\nfast\n")?;
        assert_eq!(read(&path), None);
        std::fs::remove_dir_all(dir)
    }
}
