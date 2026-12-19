# Sound effects

Sound is optional and **off by default**. Turn it on in Options (sound effects, plus a Low/Medium/High volume). The choice is saved with the other appearance settings (`sound=on`, `volume=NN`). Reduced motion is a separate setting and does not mute.

## Cues

| Cue | When |
| --- | --- |
| Deal | a fresh board appears (new deal, variant change, resume) |
| Place | a card or run lands somewhere new: click, drag, undo, autoplay, finish |
| Invalid | a dragged card is released back where it started |
| Flip | a face-down card turns face up with no card moving |
| Win | a win is recorded |
| Stuck | the no-moves notice appears |

Cues come from `card_flight`, which already watches where each card is drawn, so every variant gets them without per-game code, and the engines never decide what plays. A pass makes at most one sound and the player enforces 70 ms between sounds, so autoplay and Finish chains do not stack. Foundation-complete and run-completed sounds are not separate cues yet; they play as Place.

## Provenance

There are no audio files. `audio.rs` synthesises every sample at startup from sine tones and filtered noise written for this project, so there is nothing to license.

## Missing audio

On Linux, Solgame looks for `/dev/snd` or a PipeWire/PulseAudio socket before starting the mixer. If none exists it logs one line and stays silent. Building without the `sound` feature (`--no-default-features`) removes the backend and the app logs once that sound is unavailable. The default build needs ALSA development files (`libasound2-dev`; the Nix shell provides `alsa-lib`).
