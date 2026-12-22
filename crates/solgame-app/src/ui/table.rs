//! Table rendering and hint overlays.

pub(crate) mod freecell;
pub(crate) mod klondike;
pub(crate) mod pyramid;
pub(crate) mod spider;

use crate::{art, drop_targets, hint_cue};
use macroquad::prelude::Rect;
use solgame_app::{dial, generic_board::GenericBoard};
use solgame_core::engine::{Action as EngineAction, RuleGame, ZoneId, ZoneRole};

pub(crate) fn draw_hint(
    game: &RuleGame,
    layout: solgame_app::board::BoardLayout,
    waste: Option<Rect>,
    hint: EngineAction,
) {
    let rects = hint_rects(game, layout, waste, hint);
    // Clock's piles are turned; the mark follows the card, the arrow its box.
    let board = GenericBoard::new(game, layout);
    let angle = |index: usize| match hint {
        EngineAction::Move { from, to, .. } => {
            board.angle(if index + 1 == rects.len() { to } else { from })
        }
        _ => 0.,
    };
    let mut spots = Vec::with_capacity(rects.len());
    for (index, &rect) in rects.iter().enumerate() {
        art::turned(rect, angle(index), || drop_targets::mark(rect));
        spots.push(dial::bounds(rect, angle(index)));
    }
    let indices = match hint {
        EngineAction::Move { .. } => hint_cue::visible_indices(game, layout, waste),
        _ => Vec::new(),
    };
    hint_cue::draw(
        matches!(
            hint,
            EngineAction::Move { .. } | EngineAction::ExtractBuried { .. }
        ),
        matches!(hint, EngineAction::Pair(..)),
        &spots,
        &indices,
    );
}

/// Rectangles that show a hint: the cards to move and the pile they go to.
pub(crate) fn hint_rects(
    game: &RuleGame,
    layout: solgame_app::board::BoardLayout,
    waste: Option<Rect>,
    hint: EngineAction,
) -> Vec<Rect> {
    let board = GenericBoard::new(game, layout);
    let top = |zone: ZoneId| {
        if Some(zone) == game.spec().first_of(ZoneRole::Waste) && waste.is_some() {
            return waste;
        }
        board
            .card_rects(game, zone)
            .last()
            .copied()
            .or_else(|| board.slot(zone))
    };
    let stock = || game.spec().first_of(ZoneRole::Stock).and_then(top);
    match hint {
        EngineAction::Move { from, count, to } | EngineAction::CompoundMove { from, count, to } => {
            if count == 1 {
                return top(from).into_iter().chain(top(to)).collect();
            }
            let spots = board.card_rects(game, from);
            let at = spots.len().saturating_sub(usize::from(count));
            let source = if spots.is_empty() {
                board.slot(from).into_iter().collect()
            } else {
                spots[at..].to_vec()
            };
            source.into_iter().chain(top(to)).collect()
        }
        EngineAction::ExtractBuried { from, index, to } => {
            let source = board
                .card_rects(game, from)
                .get(usize::from(index))
                .copied();
            source.into_iter().chain(top(to)).collect()
        }
        EngineAction::Draw | EngineAction::DealRow | EngineAction::Fill | EngineAction::Redeal => {
            stock().into_iter().collect()
        }
        EngineAction::Remove(z) | EngineAction::TurnLastReserve(z) => top(z).into_iter().collect(),
        EngineAction::Pair(a, b) => top(a).into_iter().chain(top(b)).collect(),
        EngineAction::RemoveGroup(group) => group
            .as_slice()
            .iter()
            .filter_map(|&zone| top(zone))
            .collect(),
    }
}
