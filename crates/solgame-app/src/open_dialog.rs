//! What lies over the table. One dialog is open at a time, and it has the
//! keyboard and the pointer until it closes. Short questions on the message line
//! (repeat the command to confirm) are not dialogs.
use crate::appearance_panel::Panel;
use crate::catalog::Catalog;
use crate::frosted::Frosted;
use crate::options_dialog::Options;
use crate::past_deals::PastDeals;
use crate::ui::help_dialog::HelpOverlay;
use crate::ui::play_overlay::PlayOverlay;
use crate::{card_peek, deal_picker, demo, practice};

pub(crate) enum Dialog {
    Practice(practice::Practice),
    Demo(demo::Demo),
    Peek(card_peek::Peek),
    /// The player's own pause (#493). It stays when the window gets focus again.
    Paused(Frosted),
    /// The card overview, which remembers its card between visits.
    Overview,
    Play(PlayOverlay),
    Help(HelpOverlay),
    Options(Box<Options>),
    Deal(deal_picker::Picker),
    Library(Box<Catalog>),
    PastDeals(Box<PastDeals>),
}

impl Dialog {
    /// The two panels that the Help and Options keys open.
    pub(crate) fn panel(&self) -> Option<Panel> {
        match self {
            Self::Help(_) => Some(Panel::Help),
            Self::Options(_) => Some(Panel::Appearance),
            _ => None,
        }
    }

    /// What a screen reader says. Practice and the demo tell of the table instead.
    #[cfg(screen_reader)]
    pub(crate) fn title(&self) -> Option<&'static str> {
        Some(match self {
            Self::Practice(_) | Self::Demo(_) => return None,
            Self::Peek(_) | Self::Deal(_) => "Dialog",
            Self::Paused(_) => "Paused",
            Self::Overview => "Overview",
            Self::Play(_) => "Play",
            Self::Help(_) => "Help",
            Self::Options(_) => "Options",
            Self::Library(catalog) => catalog.reader_title(),
            Self::PastDeals(deals) => deals.title(),
        })
    }
}
