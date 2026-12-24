//! Table rendering and hint overlays.

pub(crate) mod board;
pub(crate) mod pyramid;
pub(crate) mod spider;

use crate::{art, hint_cue, hint_paint};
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
    let moves = matches!(
        hint,
        EngineAction::Move { .. } | EngineAction::CompoundMove { .. }
    );
    let marks: Vec<(Rect, f32)> = match rects.split_last() {
        // A run is marked as one stack.
        Some((&target, run)) if moves && run.len() > 1 && angle(0) == 0. => {
            let stack = run.iter().copied().reduce(|a, b| a.combine_with(b));
            stack.into_iter().chain([target]).map(|r| (r, 0.)).collect()
        }
        _ => (0..rects.len()).map(|i| (rects[i], angle(i))).collect(),
    };
    for (rect, angle) in marks {
        art::turned(rect, angle, || hint_paint::mark(rect));
    }
    let spots: Vec<Rect> = (0..rects.len())
        .map(|i| dial::bounds(rects[i], angle(i)))
        .collect();
    let indices = if moves {
        hint_cue::visible_indices(game, layout, waste)
    } else {
        Vec::new()
    };
    hint_cue::draw(
        moves || matches!(hint, EngineAction::ExtractBuried { .. }),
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
        EngineAction::Remove(z) | EngineAction::TurnLastReserve(z) | EngineAction::TurnUp(z) => {
            top(z).into_iter().collect()
        }
        EngineAction::Pair(..) => {
            let zones = game.removed_by(hint);
            zones.into_iter().filter_map(top).collect()
        }
        EngineAction::RemoveGroup(group) => group
            .as_slice()
            .iter()
            .filter_map(|&zone| top(zone))
            .collect(),
    }
}
