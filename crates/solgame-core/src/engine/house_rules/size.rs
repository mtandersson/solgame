//! The size of a game: its columns, free cells and decks.

use std::sync::Arc;

use super::super::registry::RuleText;
use super::super::{
    rule_text, CardState, DealRowWidth, DealStep, EmptyAccepts, Game as _, GameSpec, Layout,
    MaxRun, MoveRule, RuleGame, WinRule, ZoneId, ZoneRole, ZoneSpec,
};
use super::between;
use crate::Suit;

use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

pub const COLUMNS: std::ops::RangeInclusive<u8> = 3..=16;
pub const MAX_CELLS: u8 = 8;
pub const MAX_DECKS: u8 = 4;

/// `None` where the game has no such number, or keeps its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Size {
    pub columns: Option<u8>,
    pub cells: Option<u8>,
    pub decks: Option<u8>,
}

impl Size {
    /// The numbers that may be changed in this game.
    pub(super) fn of(spec: &GameSpec) -> Self {
        if !plain(spec) {
            return Self::default();
        }
        let count = |role| spec.zones_of(role).len() as u8;
        let own = COLUMNS.contains(&count(Tableau)) && count(Cell) <= MAX_CELLS;
        Self {
            columns: own.then_some(count(Tableau)),
            cells: (own && takes_cells(spec)).then_some(count(Cell)),
            decks: (own && spec.decks <= MAX_DECKS && takes_decks(spec)).then_some(spec.decks),
        }
    }

    pub(super) fn is_empty(self) -> bool {
        self == Self::default()
    }

    /// The game with this size, or `None` if its cards do not make such a table.
    pub(super) fn apply(self, spec: &GameSpec) -> Option<GameSpec> {
        let mut sized = spec.clone();
        if let Some(decks) = self.decks {
            sized.decks = decks;
            set_homes(&mut sized, 4 * usize::from(decks));
        }
        if let Some(cells) = self.cells {
            set_cells(&mut sized, cells.into());
        }
        if let Some(columns) = self.columns {
            set_count(&mut sized, Tableau, columns.into());
        }
        if self.columns.is_some() || self.decks.is_some() {
            set_opening(&mut sized)?;
        }
        sized.validate().ok()?;
        let game = RuleGame::new(Arc::new(sized), 0).ok()?;
        let filled = |zone: &ZoneId| !game.zone(*zone).is_empty();
        let spec = game.spec();
        let dealt: usize = game.view().zones.iter().map(|zone| zone.cards.len()).sum();
        // Every run from King to Ace ends up in a column of its own.
        let room = !matches!(spec.win, WinRule::SortedColumns(_))
            || spec.zones_of(Tableau).len() * 13 >= dealt;
        (dealt == 52 * usize::from(spec.decks)
            && room
            && spec.zones_of(Tableau).iter().all(filled)
            && spec.zones_of(Stock).iter().all(filled)
            && spec.zones_of(Reserve).iter().all(filled))
        .then(|| spec.clone())
    }
}

/// Whether the rules hold for a table of any size. Help can put just these rules
/// into words.
fn plain(spec: &GameSpec) -> bool {
    let columns: Vec<_> = spec.zones.iter().filter(|z| z.role == Tableau).collect();
    // A table with a place for every pile counts in smaller steps.
    let side_by_side = columns
        .windows(2)
        .all(|two| two[1].grid.0 == two[0].grid.0 + 1);
    let same_columns = columns.iter().all(|zone| {
        zone.layout == Layout::FanDown
            && zone.capacity.is_none()
            && zone.grid.1 == columns[0].grid.1
    });
    let rows = spec
        .deal_row
        .is_none_or(|row| row.to != Tableau || row.width == DealRowWidth::AllowFinalPartial);
    // Reserves stand beside the columns, and the cards must stay readable.
    same_columns
        && side_by_side
        && rows
        && spec.zones_of(Reserve).len() <= 4
        && between(spec).is_some()
        && spec.gather.is_none()
        && spec.rotations.is_none()
        && spec.jokers == 0
        && spec.run_suits.is_none()
        && spec.left_out.is_empty()
        && spec.home_order.is_none()
        && spec.zones.iter().all(|zone| {
            zone.blocked_by.is_empty()
                && zone.opens_after.is_none()
                && zone.refilled_by.is_empty()
                && !zone.runs_only
                && !zone.vanishes
        })
        && opening(spec).is_some()
        && rule_text::complete(RuleText::FROM_SPEC, spec, super::registry::Family::Klondike)
            .is_some()
}

/// The one step that deals the columns, if the others only fill reserves and the
/// foundations and leave the rest to the stock.
fn opening(spec: &GameSpec) -> Option<usize> {
    let mut found = None;
    for (at, step) in spec.deal.iter().enumerate() {
        match step {
            DealStep::Staircase(Tableau)
            | DealStep::OpenStaircase(Tableau)
            | DealStep::RoundRobin { role: Tableau, .. }
                if found.is_none() =>
            {
                found = Some(at);
            }
            DealStep::Heights {
                role: Tableau,
                heights,
                ..
            } if found.is_none() && level(heights.iter().copied()) => found = Some(at),
            DealStep::OpenTails {
                role: Tableau,
                columns,
            } if found.is_none() && level(columns.iter().map(|c| c.0)) => found = Some(at),
            DealStep::Rest {
                role: Stock | Reserve,
                ..
            }
            | DealStep::OneEach { role: Reserve, .. }
            | DealStep::BatchEach { role: Reserve, .. }
            | DealStep::RanksToPiles {
                role: Foundation, ..
            }
            | DealStep::RankToSuitPiles {
                role: Foundation, ..
            } => (),
            _ => return None,
        }
    }
    let at = found?;
    // Without a pile for the rest every card has a place, which only level columns can change.
    let leveled = !matches!(
        spec.deal[at],
        DealStep::Staircase(_) | DealStep::OpenStaircase(_)
    );
    (leveled || takes_rest(spec)).then_some(at)
}

/// Whether a stock or reserve takes the cards that are not dealt to the columns.
fn takes_rest(spec: &GameSpec) -> bool {
    let rest = |step: &DealStep| matches!(step, DealStep::Rest { .. });
    spec.deal.iter().any(rest)
}

/// Whether no column is more than one card longer than another.
fn level(heights: impl Iterator<Item = u8> + Clone) -> bool {
    let (low, high) = (heights.clone().min(), heights.max());
    low.zip(high).is_some_and(|(low, high)| high - low <= 1)
}

fn takes_decks(spec: &GameSpec) -> bool {
    spec.zones_of(Foundation).len() == 4 * usize::from(spec.decks)
        && !spec.deal.iter().any(|step| {
            matches!(
                step,
                DealStep::RanksToPiles { .. } | DealStep::RankToSuitPiles { .. }
            )
        })
}

fn takes_cells(spec: &GameSpec) -> bool {
    let cells = || spec.zones.iter().filter(|zone| zone.role == Cell);
    // More rows of piles than this would leave no room for the columns.
    spec.first_of(Reserve).is_none()
        && spec.zones_of(Waste).len() <= 1
        && cells().all(|zone| {
            zone.fixed_suit.is_none() && zone.empty_override.is_none() && zone.capacity == Some(1)
        })
        && spec
            .rules
            .iter()
            .any(|rule| (rule.from, rule.to) == (Tableau, Foundation))
}

/// Keep the first `count` piles of a role, or add more like the last one.
fn set_count(spec: &mut GameSpec, role: ZoneRole, count: usize) {
    let own = spec.zones_of(role);
    let Some(last) = own.last().map(|zone| zone.index()) else {
        return;
    };
    let mut seen = 0;
    let like = spec.zones[last].clone();
    let stem = like.name.trim_end_matches(|c: char| c.is_ascii_digit());
    let mut added = Vec::new();
    for number in own.len()..count {
        let mut zone = like.clone();
        // A single pile has no number, so the next one is the second.
        zone.name = format!("{stem}{}", number + 1);
        while spec
            .zones
            .iter()
            .chain(&added)
            .any(|other: &ZoneSpec| other.name == zone.name)
        {
            zone.name.push('b');
        }
        let first = spec.zones[own[0].index()].grid.0;
        zone.grid.0 = first.saturating_add(number as u8);
        added.push(zone);
    }
    spec.zones.splice(last + 1..last + 1, added);
    spec.zones.retain(|zone| {
        seen += usize::from(zone.role == role);
        zone.role != role || seen <= count
    });
}

fn set_homes(spec: &mut GameSpec, count: usize) {
    set_count(spec, Foundation, count);
    let homes = spec.zones.iter_mut().filter(|z| z.role == Foundation);
    for (i, home) in homes.enumerate() {
        if home.fixed_suit.is_some() {
            home.fixed_suit = Some(Suit::ALL[i % 4]);
        }
    }
}

fn set_cells(spec: &mut GameSpec, count: usize) {
    let had = spec.first_of(Cell).is_some();
    if count == 0 {
        spec.zones.retain(|zone| zone.role != Cell);
        spec.rules
            .retain(|rule| rule.from != Cell && rule.to != Cell);
    } else {
        if !had {
            let zone = ZoneSpec::new("cell1", Cell, Layout::Pile, (0, 2)).capacity(1);
            spec.zones.push(zone);
            add_cell_rules(spec);
        }
        set_count(spec, Cell, count);
    }
    if had == (count > 0) {
        return;
    }
    // Moves over empty columns now also use the cells, or have only the columns.
    for rule in &mut spec.rules {
        let any = rule.empty == EmptyAccepts::Any;
        rule.max_run = match (rule.max_run, count > 0) {
            (MaxRun::OneWithEmptyBuffers, true) if any => MaxRun::FreeCells,
            (MaxRun::OneWithEmptyBuffers, true) => MaxRun::FreeCellsOnly,
            (MaxRun::FreeCells | MaxRun::FreeCellsOnly, false) if any => {
                MaxRun::OneWithEmptyBuffers
            }
            (MaxRun::FreeCells | MaxRun::FreeCellsOnly, false) => MaxRun::One,
            // With only Kings in the columns a run went through the cells alone.
            (MaxRun::OneWithEmptyBuffers, false) if !any => MaxRun::One,
            (other, _) => other,
        };
        if matches!(rule.max_run, MaxRun::FreeCells | MaxRun::FreeCellsOnly) {
            rule.run = rule.onto;
        }
    }
}

/// Cards go from the columns and the waste to a cell, and from there like a card
/// of a column.
fn add_cell_rules(spec: &mut GameSpec) {
    let leaving: Vec<_> = spec
        .rules
        .iter()
        .filter(|rule| rule.from == Tableau)
        .map(|rule| MoveRule {
            from: Cell,
            max_run: MaxRun::One,
            ..*rule
        })
        .collect();
    let entering: Vec<_> = [Tableau, Waste]
        .into_iter()
        .filter(|&from| spec.first_of(from).is_some())
        .map(|from| MoveRule {
            from,
            to: Cell,
            max_run: MaxRun::One,
            empty: EmptyAccepts::Any,
            ..leaving[0]
        })
        .collect();
    spec.rules.extend(leaving);
    spec.rules.extend(entering);
}

/// Deal the columns that are there now. With a pile for the rest they keep their
/// height; without one they share all the cards.
fn set_opening(spec: &mut GameSpec) -> Option<()> {
    let columns = spec.zones_of(Tableau).len();
    let at = opening(spec)?;
    let shared = if takes_rest(spec) {
        None
    } else {
        let aside: usize = spec
            .deal
            .iter()
            .map(|step| match step {
                DealStep::OneEach { role, .. } | DealStep::Slots { role, .. } => {
                    spec.zones_of(*role).len()
                }
                DealStep::BatchEach { role, count, .. } => {
                    spec.zones_of(*role).len() * usize::from(*count)
                }
                DealStep::RanksToPiles { ranks, .. } => ranks.len(),
                DealStep::RankToSuitPiles { role, .. } => spec.zones_of(*role).len(),
                _ => 0,
            })
            .sum();
        Some((52 * usize::from(spec.decks)).checked_sub(aside)?)
    };
    let height = |column: usize, own: Option<u8>, last: u8| match shared {
        Some(cards) => (cards / columns + usize::from(column < cards % columns)) as u8,
        None => own.unwrap_or(last),
    };
    match &mut spec.deal[at] {
        DealStep::Heights {
            heights,
            face_up_tail,
            ..
        } => {
            let last = *heights.last()?;
            let open = heights.iter().all(|height| height <= face_up_tail);
            *heights = (0..columns)
                .map(|i| height(i, heights.get(i).copied(), last))
                .collect();
            // Fully open columns stay so.
            if open {
                *face_up_tail = (*face_up_tail).max(*heights.iter().max()?);
            }
        }
        DealStep::OpenTails { columns: tails, .. } => {
            let last = *tails.last()?;
            *tails = (0..columns)
                .map(|i| {
                    let (own, open) = tails.get(i).copied().unwrap_or(last);
                    let all = height(i, Some(own), last.0);
                    // Fully open columns stay so.
                    (all, if open == own { all } else { open.min(all) })
                })
                .collect();
        }
        _ => (),
    }
    Some(())
}

/// The opening table in words, for a game whose own words describe another size.
pub(super) fn layout_text(spec: &GameSpec) -> Option<String> {
    let game = RuleGame::new(Arc::new(spec.clone()), 0).ok()?;
    let columns = spec.zones_of(Tableau);
    let piles: Vec<&[CardState]> = columns.iter().map(|&zone| game.zone(zone)).collect();
    let (low, high) = (
        piles.iter().map(|pile| pile.len()).min()?,
        piles.iter().map(|pile| pile.len()).max()?,
    );
    let cards = |n: usize| if n == 1 { "card" } else { "cards" };
    let heights = if low == high {
        format!("{low} {} each", cards(low))
    } else {
        format!("{low} to {high} cards")
    };
    let hidden = piles.iter().flat_map(|pile| pile.iter());
    let open = if hidden.clone().all(|card| card.face_up) {
        "all face up"
    } else {
        "with the top cards face up"
    };
    let decks = match spec.decks {
        1 => "One deck".to_owned(),
        decks => format!("{decks} decks"),
    };
    let mut text = format!("{decks}. {} columns hold {heights}, {open}.", columns.len());
    match spec.zones_of(Cell).len() {
        0 => (),
        1 => text.push_str(" One free cell starts empty."),
        cells => text.push_str(&format!(" {cells} free cells start empty.")),
    }
    let reserve: usize = spec
        .zones_of(Reserve)
        .into_iter()
        .map(|zone| game.zone(zone).len())
        .sum();
    if reserve > 0 {
        text.push_str(&format!(" The reserve holds {reserve} {}.", cards(reserve)));
    }
    if let Some(stock) = spec.first_of(Stock) {
        let left = game.zone(stock).len();
        text.push_str(&format!(" The stock holds {left} {}.", cards(left)));
    }
    Some(text)
}
