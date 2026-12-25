//! What the Spider games draw around the shared table: their stock count and
//! the counter of completed runs that swept cards fly to.

use crate::{
    art::{text_width, words},
    board_render,
};
use macroquad::prelude::Rect;
use solgame_app::{generic_board::GenericBoard, stock_display::StockAmounts};
use solgame_core::engine::{RuleGame, ZoneRole};

const LABEL: (f32, f32) = (215., 170.);

/// Completed and required runs, counted from the home piles the board hides.
pub(crate) fn completed_runs(game: &RuleGame) -> (usize, usize) {
    let homes = game.spec().zones_of(ZoneRole::Foundation);
    let cards: usize = homes.iter().map(|&zone| game.zone(zone).len()).sum();
    (cards / 13, homes.len())
}

/// Where swept runs glide to: just after the counter text, mid-height.
pub(crate) fn completed_runs_dest() -> Rect {
    let width = text_width("COMPLETED RUNS: 0 / 8", 24.);
    Rect::new(LABEL.0 + width + 16., LABEL.1 - 40., 52., 70.)
}

pub(crate) fn render_counter(game: &RuleGame, board: &GenericBoard) {
    let deck = game
        .spec()
        .first_of(ZoneRole::Stock)
        .and_then(|zone| board.slot(zone));
    if let (Some(deck), Some(amount)) = (deck, StockAmounts::for_game(game).current) {
        if amount.count() > 0 {
            board_render::stock_caption(
                deck,
                &amount.caption(),
                deck.bottom() + 20.,
                17.,
                crate::table_theme::caption(),
            );
        }
    }
    let (completed, required) = completed_runs(game);
    words(
        &format!("COMPLETED RUNS: {completed} / {required}"),
        LABEL.0,
        LABEL.1,
        24.,
        crate::table_theme::caption(),
    );
}
