//! What tells the FreeCell profiles apart.
use crate::{
    engine::{ColourRule, EmptyAccepts, Link, MaxRun, RankStep, SuitRule},
    Rank,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Classic,
    Bakers,
    EightOff,
    Seahaven,
}

impl Profile {
    pub(crate) const fn opening_height(self) -> Option<usize> {
        match self {
            Self::EightOff => Some(6),
            Self::Seahaven => Some(5),
            _ => None,
        }
    }

    pub const fn column_count(self) -> usize {
        if matches!(self, Self::Seahaven) {
            10
        } else {
            8
        }
    }

    pub const fn cell_count(self) -> usize {
        match self {
            Self::EightOff => 8,
            _ => 4,
        }
    }

    pub const fn can_move_runs(self) -> bool {
        !matches!(self, Self::EightOff | Self::Seahaven)
    }

    pub(crate) const fn max_tableau_run(self) -> MaxRun {
        if self.can_move_runs() {
            MaxRun::FreeCells
        } else {
            MaxRun::One
        }
    }

    pub const fn king_vacancy(self) -> bool {
        matches!(self, Self::EightOff | Self::Seahaven)
    }

    pub(crate) const fn vacancy(self) -> EmptyAccepts {
        if self.king_vacancy() {
            EmptyAccepts::Rank(Rank::King)
        } else {
            EmptyAccepts::Any
        }
    }

    pub const fn tableau_link(self) -> Link {
        Link {
            rank: RankStep::Descending,
            colour: match self {
                Self::Classic => ColourRule::Alternating,
                Self::Bakers | Self::EightOff | Self::Seahaven => ColourRule::Any,
            },
            suit: match self {
                Self::Classic => SuitRule::Any,
                Self::Bakers | Self::EightOff | Self::Seahaven => SuitRule::Same,
            },
        }
    }
}
