//! Copying with an honest message. A browser may refuse, and answers later. A
//! desktop is asked for the text back, and it is saved to a file if that fails.
use solgame_app::platform;

#[cfg(any(test, target_os = "windows", target_os = "macos"))]
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod keep;
#[cfg(not(target_arch = "wasm32"))]
mod native;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Copied {
    Deal,
    GameState,
    Rules,
}

impl Copied {
    const ALL: [Self; 3] = [Self::Deal, Self::GameState, Self::Rules];

    /// Start copying and return the message to show.
    #[cfg(target_arch = "wasm32")]
    pub fn copy(self, text: &str) -> String {
        platform::copy(text);
        self.message(platform::copied()).to_owned()
    }

    /// Copy and return the message to show.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn copy(self, text: &str) -> String {
        native::copy(self, text)
    }

    fn message(self, copied: Option<bool>) -> &'static str {
        match (self, copied) {
            (Self::Deal, None) => "Copying the deal…",
            (Self::Deal, Some(true)) => "Deal copied to clipboard.",
            (Self::Deal, Some(false)) => "Could not copy the deal.",
            (Self::GameState, None) => "Copying the game state…",
            (Self::GameState, Some(true)) => "Game state copied to clipboard.",
            (Self::GameState, Some(false)) => "Could not copy the game state.",
            (Self::Rules, None) => "Copying the rules…",
            (Self::Rules, Some(true)) => "Rules copied. Another player can paste them here.",
            (Self::Rules, Some(false)) => "Could not copy the rules.",
        }
    }
}

/// Once a frame: replace a "Copying…" message when the outcome is known, and
/// keep the copied text on the clipboard.
pub fn settle(status: &mut Option<String>) {
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    keep::restore();
    settle_with(status, platform::copied());
}

fn settle_with(status: &mut Option<String>, copied: Option<bool>) {
    if let Some(what) = Copied::ALL
        .into_iter()
        .find(|what| status.as_deref() == Some(what.message(None)))
    {
        *status = Some(what.message(copied).to_owned());
    }
}

#[test]
fn a_copy_is_only_confirmed_once_it_worked() {
    for what in Copied::ALL {
        for worked in [true, false] {
            let mut status = Some(what.message(None).to_owned());
            settle_with(&mut status, None);
            assert_eq!(status.as_deref(), Some(what.message(None)));
            settle_with(&mut status, Some(worked));
            assert_eq!(status.as_deref(), Some(what.message(Some(worked))));
        }
    }
    let mut other = Some("Deal saved locally.".to_owned());
    settle_with(&mut other, Some(false));
    assert_eq!(other.as_deref(), Some("Deal saved locally."));
}
