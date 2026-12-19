# Solgame sound effects

All seven effects are original synthesized tones defined in
[`src/sound.rs`](../../src/sound.rs). No recordings, external samples, or
third-party music are included. Each tone combines a sine wave and a quiet
second harmonic, with a short attack and quadratic decay. The note sequences
and envelopes are generated at playback time as 24 kHz mono signed PCM.

On Linux, the desktop player passes this PCM to ALSA's `aplay` through
standard input. The Nix development shell includes it via `alsa-utils`.
If the program or device is unavailable, the audio worker reports the
failure once and stops for the session. Playback is optional.
