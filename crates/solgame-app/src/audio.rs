//! Optional playback of the game's cues. No window or graphics context is required.
use crate::feedback::Cue;

/// Submit an effect without waiting for playback. True means the request was
/// accepted. A full queue or an unavailable device may drop the effect.
pub trait Audio {
    fn try_play(&mut self, cue: Cue, volume: u8) -> bool;
}

#[cfg(not(target_arch = "wasm32"))]
pub type SystemAudio = NativeAudio;
#[cfg(target_arch = "wasm32")]
pub type SystemAudio = BrowserAudio;

#[cfg(target_arch = "wasm32")]
#[derive(Default)]
pub struct BrowserAudio;

#[cfg(target_arch = "wasm32")]
impl Audio for BrowserAudio {
    fn try_play(&mut self, cue: Cue, volume: u8) -> bool {
        crate::platform::play(&samples(cue, volume), RATE as u32);
        true
    }
}

#[cfg(not(target_arch = "wasm32"))]
use std::{
    io::{self, Write},
    process::{Command, Stdio},
    sync::mpsc::{sync_channel, Receiver, SyncSender},
};

/// Start at most one worker, and only after the player enables sound.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct NativeAudio {
    sender: std::cell::OnceCell<Option<SyncSender<(Cue, u8)>>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Audio for NativeAudio {
    fn try_play(&mut self, cue: Cue, volume: u8) -> bool {
        let sender = self.sender.get_or_init(|| {
            let (tx, rx) = sync_channel(1);
            match std::thread::Builder::new()
                .name("solgame-audio".into())
                .spawn(move || playback_loop(rx, play))
            {
                Ok(_) => Some(tx),
                Err(error) => {
                    eprintln!("Sound disabled for this session: {error}");
                    None
                }
            }
        });
        sender
            .as_ref()
            .is_some_and(|tx| tx.try_send((cue, volume)).is_ok())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn playback_loop(rx: Receiver<(Cue, u8)>, mut output: impl FnMut(Cue, u8) -> io::Result<()>) {
    for (cue, volume) in rx {
        if let Err(error) = output(cue, volume) {
            eprintln!("Sound disabled for this session: {error}");
            break;
        }
    }
}

const RATE: usize = 24000;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn unavailable_output_stops_the_worker_and_rejects_later_cues() {
        let (tx, rx) = sync_channel(1);
        let mut audio = NativeAudio {
            sender: std::cell::OnceCell::from(Some(tx)),
        };
        assert!(audio.try_play(Cue::Deal, 25));
        assert!(!audio.try_play(Cue::Flip, 50));
        playback_loop(rx, |cue, volume| {
            assert_eq!((cue, volume), (Cue::Deal, 25));
            Err(io::Error::other("no device"))
        });
        assert!(!audio.try_play(Cue::Win, 100));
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
