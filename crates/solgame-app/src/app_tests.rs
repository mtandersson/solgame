//! Tests that play through the whole app: the table, its input, saving and dialogs.

use crate::deal_motion::Dealt;
use crate::ui::checkpoint_dialog::{
    CHECKPOINT_CANCEL, CHECKPOINT_CONFIRM, CHECKPOINT_PANEL, RESUME_RECT, SAVE_RECT,
};
use crate::ui::history_dialog::HISTORY_PANEL;
use crate::ui::table::{board::DEALING, hint_rects};
use crate::*;
use solgame_app::history::Variant;
use solgame_app::host::PlayKeyEffect;
use solgame_core::scoring::Mode as ScoringMode;

mod dealing_and_keys;
mod identity;
mod moves;
mod right_click;
mod saving;
mod shortcuts;
mod table;

pub(crate) fn spider_spec(id: &str) -> CatalogVariant {
    CatalogVariant::Spec(solgame_app::spec_game::SpecGame::from_id(id).unwrap())
}

pub(crate) fn column_spot(table: &GenericTable, column: usize, index: usize) -> GenericSpot {
    GenericSpot {
        zone: table.game.spec().zones_of(ZoneRole::Tableau)[column],
        index,
    }
}

pub(crate) fn pile(table: &GenericTable, column: usize) -> &[solgame_core::engine::CardState] {
    table
        .game
        .zone(table.game.spec().zones_of(ZoneRole::Tableau)[column])
}

/// Move the top `count` cards of one column onto another.
pub(crate) fn carry(table: &mut GenericTable, from: usize, count: usize, to: usize) {
    let source = column_spot(table, from, pile(table, from).len() - count);
    let target = column_spot(table, to, pile(table, to).len().saturating_sub(1));
    table.transfer(source, target);
}

pub(crate) fn forty_thieves() -> solgame_app::spec_game::SpecGame {
    solgame_app::spec_game::SpecGame::from_id("forty-thieves").expect("registered")
}
