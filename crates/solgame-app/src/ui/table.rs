//! Table rendering and hint overlays.

pub(crate) mod freecell;
pub(crate) mod klondike;
pub(crate) mod pyramid;
pub(crate) mod spider;

use crate::{drop_targets, hint_cue};
use macroquad::prelude::Rect;
use solgame_app::{generic_board::GenericBoard, pyramid_board};
use solgame_core::engine::{Action as EngineAction, RuleGame, ZoneId, ZoneRole};

pub(crate) fn draw_hint(
    game: &RuleGame,
    layout: Option<solgame_app::board::BoardLayout>,
    waste: Option<Rect>,
    hint: EngineAction,
) {
    let rects = hint_rects(game, layout, waste, hint);
    for &rect in &rects {
        drop_targets::mark(rect);
    }
    let indices = match (hint, layout) {
        (EngineAction::Move { .. }, Some(layout)) => hint_cue::visible_indices(game, layout, waste),
        _ => Vec::new(),
    };
    hint_cue::draw(
        matches!(
            hint,
            EngineAction::Move { .. } | EngineAction::ExtractBuried { .. }
        ),
        matches!(hint, EngineAction::Pair(..)),
        &rects,
        &indices,
    );
}

/// Rectangles that show a hint: the cards to move and the pile they go to.
pub(crate) fn hint_rects(
    game: &RuleGame,
    layout: Option<solgame_app::board::BoardLayout>,
    waste: Option<Rect>,
    hint: EngineAction,
) -> Vec<Rect> {
    let board = layout.map(|l| GenericBoard::new(game, l));
    let top = |zone: ZoneId| {
        if let Some(board) = &board {
            if Some(zone) == game.spec().first_of(ZoneRole::Waste) && waste.is_some() {
                return waste;
            }
            return board
                .card_rects(game, zone)
                .last()
                .copied()
                .or_else(|| board.slot(zone));
        }
        match game.spec().zones[zone.index()].role {
            ZoneRole::Stock => Some(pyramid_board::stock_rect()),
            ZoneRole::Waste => Some(pyramid_board::waste_rect()),
            _ => game
                .spec()
                .zones_of(ZoneRole::Pyramid)
                .iter()
                .position(|z| *z == zone)
                .and_then(|i| pyramid_board::pyramid_rects().nth(i).map(|(_, r)| r)),
        }
    };
    let stock = || game.spec().first_of(ZoneRole::Stock).and_then(top);
    match hint {
        EngineAction::Move { from, count, to } | EngineAction::CompoundMove { from, count, to } => {
            if count == 1 {
                return top(from).into_iter().chain(top(to)).collect();
            }
            let Some(board) = board.as_ref() else {
                return top(from).into_iter().chain(top(to)).collect();
            };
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
                .as_ref()
                .and_then(|b| b.card_rects(game, from).get(usize::from(index)).copied());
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
