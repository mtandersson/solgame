//! Player-chosen animation speed (#498): how long card glides, turns, deals
//! and foundation pulses take (the win celebration is not included). Purely visual - rules and the clock never
//! read it, and Auto only does in Clock, which it plays through - and reduced motion still wins over any speed.
use crate::appearance::{atomic_save, user_config};
use std::{
    cell::Cell,
    io::{self, Read},
    path::Path,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Speed {
    /// No card glides, turns, deal animation or foundation pulse. (The win
    /// celebration is not covered; reduced motion controls that.)
    Instant,
    Fast,
    #[default]
    Normal,
    Slow,
}

impl Speed {
    pub const ALL: [Speed; 4] = [Speed::Instant, Speed::Fast, Speed::Normal, Speed::Slow];

    /// Multiplier for every animation duration; zero means "no animation".
    pub fn scale(self) -> f32 {
        match self {
            Speed::Instant => 0.,
            Speed::Fast => 0.5,
            Speed::Normal => 1.,
            Speed::Slow => 2.,
        }
    }

    pub fn next(self) -> Speed {
        let at = Self::ALL.iter().position(|&s| s == self).unwrap_or(2);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }

    pub fn label(self) -> &'static str {
        match self {
            Speed::Instant => "Animation speed: Instant",
            Speed::Fast => "Animation speed: Fast",
            Speed::Normal => "Animation speed: Normal",
            Speed::Slow => "Animation speed: Slow",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Speed::Instant => "instant",
            Speed::Fast => "fast",
            Speed::Normal => "normal",
            Speed::Slow => "slow",
        }
    }

    fn from_key(key: &str) -> Option<Speed> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }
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
    current().scale()
}

/// Duration multiplier that is never zero, for dividing by. Instant disables
/// the animations before this is read.
pub fn stretch() -> f32 {
    scale().max(1e-3)
}

pub fn animated() -> bool {
    scale() > 0.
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
    let speed = current().next();
    SPEED.set(speed);
    if let Some(path) = user_config("animation-speed.conf") {
        if let Err(error) = write(&path, speed) {
            eprintln!("Could not save the animation speed: {error}");
        }
    }
    speed
}

fn read(path: &Path) -> Option<Speed> {
    let mut text = String::new();
    solgame_app::files::File::open(path)
        .ok()?
        .take(64)
        .read_to_string(&mut text)
        .ok()?;
    let mut lines = text.lines();
    (lines.next()? == HEADER).then_some(())?;
    Speed::from_key(lines.next()?)
}

fn write(path: &Path, speed: Speed) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        solgame_app::files::create_dir_all(parent)?;
    }
    atomic_save(path, format!("{HEADER}\n{}\n", speed.key()).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speeds_cycle_through_instant_to_slow_and_back_with_distinct_scales() {
        let mut seen = vec![Speed::Instant];
        let mut speed = Speed::Instant.next();
        while speed != Speed::Instant {
            seen.push(speed);
            speed = speed.next();
        }
        assert_eq!(seen, Speed::ALL);
        let scales: Vec<f32> = Speed::ALL.iter().map(|s| s.scale()).collect();
        assert!(scales.windows(2).all(|w| w[0] < w[1]) && scales[0] == 0.);
        assert_eq!(Speed::default().scale(), 1.);
    }

    #[test]
    fn saved_speed_round_trips_and_garbage_means_normal() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-speed-{}", std::process::id()));
        let path = dir.join("animation-speed.conf");
        for speed in Speed::ALL {
            write(&path, speed)?;
            assert_eq!(read(&path), Some(speed));
        }
        std::fs::write(&path, "solgame-speed-v1\nwarp\n")?;
        assert_eq!(read(&path), None);
        std::fs::write(&path, "other\nfast\n")?;
        assert_eq!(read(&path), None);
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn labels_name_the_speed() {
        assert!(Speed::ALL
            .iter()
            .all(|s| s.label().starts_with("Animation speed: ")));
    }
}
