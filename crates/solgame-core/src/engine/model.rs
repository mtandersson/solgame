//! Shared, zone-addressed types used by every game: actions, events, views.

use std::fmt;

use super::spec::{Layout, ZoneId, ZoneRole};
use crate::Card;

/// Stable identity of a physical card within one deal. Assigned before
/// shuffling, so equal rank/suit cards remain distinguishable through undo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CardInstanceId(pub usize);

/// A card with its facing. The only card-in-zone representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardState {
    pub instance: CardInstanceId,
    pub card: Card,
    pub face_up: bool,
}

/// Maximum selected tableau slots in an atomic group removal.
pub const MAX_GROUP_SLOTS: usize = 9;

/// Canonical ordered, unique tableau zone IDs for one group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupSlots {
    zones: [ZoneId; MAX_GROUP_SLOTS],
    len: u8,
}

impl GroupSlots {
    pub fn new(selected: &[ZoneId]) -> Option<Self> {
        if !(2..=MAX_GROUP_SLOTS).contains(&selected.len()) {
            return None;
        }
        let mut zones = [ZoneId(0); MAX_GROUP_SLOTS];
        let used = &mut zones[..selected.len()];
        used.copy_from_slice(selected);
        used.sort_unstable_by_key(|zone| zone.index());
        if used.windows(2).any(|pair| pair[0] == pair[1]) {
            return None;
        }
        Some(Self {
            zones,
            len: selected.len() as u8,
        })
    }

    pub fn as_slice(&self) -> &[ZoneId] {
        &self.zones[..usize::from(self.len)]
    }
}

/// Every player intent, for every game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Move the top `count` cards of `from` (kept in order) onto `to`.
    Move { from: ZoneId, count: u8, to: ZoneId },
    /// A visible descending run proved by ordinary moves through empty buffers.
    CompoundMove { from: ZoneId, count: u8, to: ZoneId },
    /// Spend the permitted draw to play one face-up card underneath another.
    /// The index is zero-based from the bottom of the source fan.
    ExtractBuried {
        from: ZoneId,
        index: u16,
        to: ZoneId,
    },
    /// Stock to waste, or recycle the waste when the stock is empty.
    Draw,
    /// Explicitly turn the sole remaining face-down card of an opted-in reserve.
    TurnLastReserve(ZoneId),
    /// Turn up a hidden card in a memory game. Two open cards that do not match
    /// are turned down first; two that match are removed.
    TurnUp(ZoneId),
    /// Remove the playable top card of a zone (a lone king in Pyramid).
    Remove(ZoneId),
    /// Remove the playable top cards of two zones together.
    Pair(ZoneId, ZoneId),
    /// Remove an explicitly confirmed group of visible tableau cards.
    RemoveGroup(GroupSlots),
    /// Deal one stock card per enabled target, in the deal-row rule's order.
    DealRow,
    /// Compact the board and fill its trailing slots from stock.
    Fill,
    /// Shuffle and lay out the loose cards in a blocked gaps grid.
    Redeal,
}

/// What happened, for animation, sound and statistics. Never decides rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    CardsMoved {
        from: ZoneId,
        to: ZoneId,
        count: u8,
    },
    CardFlipped {
        zone: ZoneId,
        index: u16,
        face_up: bool,
    },
    StockRecycled,
    /// A finished run or set was swept off a pile into a collection pile
    /// (Spider and its relatives). Follows the `CardsMoved` of the same sweep,
    /// so renderers can play one clear animation for every such game.
    RunCompleted {
        from: ZoneId,
        to: ZoneId,
        count: u8,
    },
    Won,
}

pub type Events = Vec<Event>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    Won,
    /// Not won and no legal action remains.
    Stuck,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IllegalMove {
    UnknownZone,
    SameZone,
    Empty,
    CountOutOfRange,
    FaceDown,
    BrokenRun,
    NoRule,
    RunTooLong,
    DoesNotFit,
    NoStock,
    NoRedeals,
    BlockedByEmptyZone,
    GameOver,
    NothingToFill,
    NotPlayable,
}

impl fmt::Display for IllegalMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnknownZone => "zone does not exist",
            Self::SameZone => "source and destination are the same",
            Self::Empty => "no card is available",
            Self::CountOutOfRange => "not that many cards in the zone",
            Self::FaceDown => "cannot move a face-down card",
            Self::BrokenRun => "cards do not form a valid run",
            Self::NoRule => "this game has no move between those zones",
            Self::RunTooLong => "only one card can be moved there",
            Self::DoesNotFit => "cards do not fit the destination",
            Self::NoStock => "this game has no stock",
            Self::NoRedeals => "no redeals remain",
            Self::GameOver => "the game is over",
            Self::NothingToFill => "the board cannot be filled or compacted",
            Self::NotPlayable => "that card is covered or not on top",
            Self::BlockedByEmptyZone => "fill every empty zone first",
        })
    }
}
impl std::error::Error for IllegalMove {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneView<'a> {
    pub id: ZoneId,
    pub name: &'a str,
    pub role: ZoneRole,
    pub layout: Layout,
    pub grid: (u8, u8),
    /// Bottom to top.
    pub cards: &'a [CardState],
}

/// Flat, rule-free picture of the table. Renderers and input work from this alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View<'a> {
    pub zones: Vec<ZoneView<'a>>,
}

/// The engine interface shared by every rule set.
pub trait Game {
    fn view(&self) -> View<'_>;
    fn legal_actions(&self) -> Vec<Action>;
    fn can_apply(&self, action: Action) -> bool {
        self.check(action).is_ok()
    }
    fn check(&self, action: Action) -> Result<(), IllegalMove>;
    /// Apply an action; an illegal one changes nothing and consumes no undo step.
    fn apply(&mut self, action: Action) -> Result<Events, IllegalMove>;
    fn undo(&mut self) -> bool;
    fn can_redo(&self) -> bool;
    fn redo(&mut self) -> bool;
    fn move_count(&self) -> usize;
    fn outcome(&self) -> Outcome;
}
