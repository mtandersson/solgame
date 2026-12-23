//! What can open over a deal in play: the context menu, the pile list, the
//! notes and the daily patience calendar. One is open at a time, and it takes
//! all input until the frame after it closes.

use crate::{backup_dialog, context_menu, daily, notes, piles};
use crate::{context_menu::ContextMenu, daily::Daily, notes::Notes, piles::Piles};
use macroquad::prelude::Vec2;

pub(crate) enum PlayOverlay {
    Menu(ContextMenu),
    Piles(Piles),
    Notes(Notes),
    Daily(Daily),
    Backup(Box<backup_dialog::Dialog>),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Open,
    Close,
    /// Close, and start the daily patience of this day.
    Play(daily::Day),
    /// Close Solgame and start it again.
    Restart,
}

impl PlayOverlay {
    /// One frame of input. `mouse` is the pointer on the board, which the
    /// context menu uses; the others have a frame of their own.
    pub(crate) fn input(&mut self, mouse: Vec2, pressed: bool) -> Outcome {
        match self {
            Self::Menu(menu) => menu.input(mouse, pressed).into(),
            Self::Piles(piles) => piles.input(pressed).into(),
            Self::Notes(notes) => notes.input(pressed).into(),
            Self::Daily(daily) => daily.input(pressed).into(),
            Self::Backup(backup) => backup.input(pressed).into(),
        }
    }

    pub(crate) fn draw(&self) {
        match self {
            Self::Menu(menu) => menu.draw(),
            Self::Piles(piles) => piles.draw(),
            Self::Notes(notes) => notes.draw(),
            Self::Daily(daily) => daily.draw(),
            Self::Backup(backup) => backup.draw(),
        }
    }

    /// Whether closing the page now would lose typed text.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn unsaved(&self) -> bool {
        matches!(self, Self::Notes(notes) if notes.unsaved())
    }
}

macro_rules! open_or_close {
    ($($module:ident),*) => {$(
        impl From<$module::Outcome> for Outcome {
            fn from(outcome: $module::Outcome) -> Self {
                match outcome {
                    $module::Outcome::Open => Self::Open,
                    $module::Outcome::Close => Self::Close,
                }
            }
        }
    )*};
}
open_or_close!(context_menu, piles, notes);

impl From<backup_dialog::Outcome> for Outcome {
    fn from(outcome: backup_dialog::Outcome) -> Self {
        match outcome {
            backup_dialog::Outcome::Open => Self::Open,
            backup_dialog::Outcome::Close => Self::Close,
            backup_dialog::Outcome::Restart => Self::Restart,
        }
    }
}

impl From<daily::Outcome> for Outcome {
    fn from(outcome: daily::Outcome) -> Self {
        match outcome {
            daily::Outcome::Waiting => Self::Open,
            daily::Outcome::Close => Self::Close,
            daily::Outcome::Play(day) => Self::Play(day),
        }
    }
}

#[test]
fn only_the_calendar_starts_a_deal() {
    assert_eq!(Outcome::from(context_menu::Outcome::Close), Outcome::Close);
    assert_eq!(Outcome::from(piles::Outcome::Open), Outcome::Open);
    assert_eq!(Outcome::from(notes::Outcome::Close), Outcome::Close);
    assert_eq!(Outcome::from(daily::Outcome::Waiting), Outcome::Open);
    assert_eq!(Outcome::from(daily::Outcome::Close), Outcome::Close);
    assert_eq!(Outcome::from(daily::Outcome::Play(7)), Outcome::Play(7));
}
