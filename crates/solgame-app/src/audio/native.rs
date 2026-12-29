use super::{samples, Audio, Cue, RATE};
use std::{
    io::{self, Write},
    process::{Command, Stdio},
    sync::mpsc::{sync_channel, Receiver, SyncSender},
};

/// Start at most one worker, and only after the player enables sound.
#[derive(Default)]
pub struct NativeAudio {
    sender: std::cell::OnceCell<Option<SyncSender<(Cue, u8)>>>,
}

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

fn playback_loop(rx: Receiver<(Cue, u8)>, mut output: impl FnMut(Cue, u8) -> io::Result<()>) {
    for (cue, volume) in rx {
        if let Err(error) = output(cue, volume) {
            eprintln!("Sound disabled for this session: {error}");
            break;
        }
    }
}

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
    let result = match child.stdin.take() {
        Some(mut stdin) => stdin.write_all(&samples(cue, volume)),
        None => Ok(()),
    };
    let status = child.wait()?;
    result?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("ALSA playback unavailable"))
    }
}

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
