//! Copying with an honest message: a browser may refuse, and answers later.
use solgame_app::platform;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Copied {
    Deal,
    GameState,
}

impl Copied {
    const ALL: [Self; 2] = [Self::Deal, Self::GameState];

    /// Start copying and return the message to show.
    pub fn copy(self, text: &str) -> &'static str {
        platform::copy(text);
        self.message(platform::copied())
    }

    fn message(self, copied: Option<bool>) -> &'static str {
        match (self, copied) {
            (Self::Deal, None) => "Copying the deal…",
            (Self::Deal, Some(true)) => "Deal copied to clipboard.",
            (Self::Deal, Some(false)) => "Could not copy the deal.",
            (Self::GameState, None) => "Copying the game state…",
            (Self::GameState, Some(true)) => "Game state copied to clipboard.",
            (Self::GameState, Some(false)) => "Could not copy the game state.",
        }
    }
}

/// Replace a "Copying…" message once the outcome is known.
pub fn settle(status: &mut Option<&'static str>) {
    settle_with(status, platform::copied());
}

fn settle_with(status: &mut Option<&'static str>, copied: Option<bool>) {
    if let Some(what) = Copied::ALL
        .into_iter()
        .find(|what| *status == Some(what.message(None)))
    {
        *status = Some(what.message(copied));
    }
}

#[test]
fn a_copy_is_only_confirmed_once_it_worked() {
    for what in Copied::ALL {
        for worked in [true, false] {
            let mut status = Some(what.message(None));
            settle_with(&mut status, None);
            assert_eq!(status, Some(what.message(None)));
            settle_with(&mut status, Some(worked));
            assert_eq!(status, Some(what.message(Some(worked))));
        }
    }
    let mut other = Some("Deal saved locally.");
    settle_with(&mut other, Some(false));
    assert_eq!(other, Some("Deal saved locally."));
}
