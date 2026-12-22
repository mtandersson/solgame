//! Library filters by how far the player has come with each game.
use super::{Catalog, Variant, VARIANTS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PlayStatus {
    Unplayed,
    Started,
    InProgress,
    Won,
    NotWon,
}

/// "Any status", which clears the filter, followed by every status.
pub(super) const STATUS_CHIPS: usize = 1 + PlayStatus::ALL.len();

impl PlayStatus {
    pub(super) const ALL: [Self; 5] = [
        Self::Unplayed,
        Self::Started,
        Self::InProgress,
        Self::Won,
        Self::NotWon,
    ];

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Unplayed => "Unplayed",
            Self::Started => "Started",
            Self::InProgress => "In progress",
            Self::Won => "Won",
            Self::NotWon => "Not won yet",
        }
    }
}

impl Catalog {
    /// Note the deal on the table, which has no save slot while it is played.
    pub fn mark_live(&mut self, variant: Variant) {
        self.live = Some(variant);
    }

    /// `None` when the answer depends on history that could not be read.
    pub(super) fn has_status(&self, index: usize, status: PlayStatus) -> Option<bool> {
        let live = self.live == Some(VARIANTS[index]);
        if status == PlayStatus::InProgress {
            return Some(live || self.saved[index]);
        }
        let record = self
            .stats
            .as_ref()?
            .as_ref()
            .ok()?
            .for_variant(VARIANTS[index].history_variant());
        let won = record.wins > 0;
        let started = live || self.unfinished[index] || record.played() > 0;
        Some(match status {
            PlayStatus::Unplayed => !started,
            PlayStatus::Started => started,
            PlayStatus::Won => won,
            // Unplayed games have not been won either.
            PlayStatus::NotWon => !won,
            PlayStatus::InProgress => unreachable!("answered without history"),
        })
    }

    pub(super) fn choose_status(&mut self, chip: usize) {
        self.status = chip.checked_sub(1).map(|i| PlayStatus::ALL[i]);
        self.rebuild();
    }

    pub(super) fn status_position(&self) -> usize {
        PlayStatus::ALL
            .iter()
            .position(|&s| Some(s) == self.status)
            .map_or(0, |i| i + 1)
    }

    /// Games with this status in the chosen category and search.
    pub(super) fn status_count(&self, status: PlayStatus) -> Option<usize> {
        self.scope.iter().try_fold(0, |count, &index| {
            Some(count + usize::from(self.has_status(index, status)?))
        })
    }

    pub(super) fn status_unreadable(&self) -> bool {
        self.status
            .is_some_and(|status| self.status_count(status).is_none())
    }
}
