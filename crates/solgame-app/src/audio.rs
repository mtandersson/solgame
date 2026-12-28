//! Optional playback of the game's cues. No window or graphics context is required.
use crate::feedback::Cue;

/// Submit an effect without waiting for playback. True means the request was
/// accepted. A full queue or an unavailable device may drop the effect.
pub trait Audio {
    fn try_play(&mut self, cue: Cue, volume: u8) -> bool;
}

pub use crate::platform::SystemAudio;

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
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::NativeAudio;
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

#[cfg(test)]
mod tests {
    use super::*;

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
