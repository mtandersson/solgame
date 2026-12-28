// A terminal shares these modules with the window but not all they do. What only
// the window uses is then left out of the program.
#![cfg_attr(
    not(feature = "window"),
    allow(dead_code, unused_imports, clippy::needless_return)
)]
#[cfg(not(any(feature = "window", feature = "tui")))]
compile_error!("turn on the feature `window`, `tui` or both");

use solgame_app::generic_board::GenericBoard;
use solgame_app::generic_table::{GenericTable, Spot as GenericSpot};
use solgame_core::engine::{
    Action as EngineAction, Course, Game as _, Outcome as GenericOutcome, RuleGame, ZoneId,
    ZoneRole,
};
mod app_icon;
#[cfg(test)]
mod app_tests;
mod appearance;
mod appearance_panel;
mod art;
mod auto_policy;
mod autosave;
mod backup_dialog;
mod board_frame;
mod board_render;
mod card_flight;
mod card_overview;
mod card_peek;
mod catalog;
mod chrome;
mod clipboard;
mod context_menu;
mod daily;
mod deal_ledger;
mod deal_motion;
mod deal_picker;
mod demo;
mod dialog_style;
mod drop_targets;
mod empty_pile;
mod faces_dialog;
mod file_list;
mod fit_cues;
mod foundation_motion;
mod frosted;
mod held;
mod help_map;
mod hint_cue;
mod hint_paint;
mod history_replay;
mod look_picker;
mod lost_warning;
mod menu_frame;
mod motion_speed;
mod notes;
mod open_dialog;
mod options_demo;
mod options_dialog;
mod own_faces;
mod own_picture;
mod palette;
mod past_deals;
mod pause;
mod picture_dialog;
mod pile_help;
mod piles;
mod practice;
mod recent_games;
mod render_gl;
mod rules_help;
mod run_clear;
mod screen_reader;
mod series;
mod series_dialog;
mod shortcut_help;
mod sound;
mod spacing_setting;
mod start_screen;
mod state_report;
mod statistics;
mod system_theme;
mod table_input;
mod table_theme;
mod themes;
mod toolkit;
#[cfg(all(feature = "tui", not(target_arch = "wasm32")))]
mod tui;
mod ui;
use solgame_app::table_motion::TableMotion;
use table_input::{release, Gesture};
use ui::checkpoint_dialog::{
    accept_checkpoint, checkpoint_dialog, checkpoint_frame, checkpoint_input,
};
use ui::help_dialog::{
    active_rules, help_panel_route, render_rules_dialog, HelpFrame, HelpOverlay,
};
use ui::play_overlay::{self, PlayOverlay};
use ui::table::board::{draw_foundation_motion, paint_dealt, render_generic};
use ui::table::draw_hint;
use ui::table::spider;
mod victory;
mod view_options;
mod viewport;
mod wikipedia;
mod win_dialog;
mod window_size;
mod zip;

#[cfg(test)]
use app_tests::{column_spot, spider_spec};
use appearance::{Appearance, InputStyle};
use appearance_panel::Panel;
use art::{
    card_back_themed, card_turning, centered, covered_face, draw_flights, face_themed, focus_frame,
    frame, plate, rgb, words,
};
use catalog::{Catalog, CatalogAction};
use deal_motion::{DealMotion, DealPointer};
use foundation_motion::FoundationMotion;
use macroquad::prelude::*;
use open_dialog::Dialog;
use options_dialog::Options;
use own_picture::Place;
use past_deals::PastDeals;
use solgame_app::history::{AttemptId, History, RecordedScore, Win};
use solgame_app::resume::Store;
use solgame_app::spec_game::SpecGame;
use solgame_core::DrawProfile;
use start_screen::{Start, StartScreen};
use viewport::Viewport;

const W: f32 = 1000.;
const H: f32 = 685.;
const CW: f32 = 117.;
const CH: f32 = 145.;
const TOP: f32 = 108.;

/// A card released by a drag glides from the pointer to where the board
/// puts it, which is back home when the drop was refused.
fn generic_hit(table: &GenericTable, p: Vec2) -> Option<GenericSpot> {
    host::BoardView {
        game: &table.game,
        board: &GenericBoard::new(&table.game, generic_layout(table)),
    }
    .hit(p)
    .map(|hit| GenericSpot {
        zone: hit.zone,
        index: hit.index,
    })
}

/// The pile a drag that ends at `p` drops the cards on.
fn generic_drop(table: &GenericTable, held: Option<&held::Held>, p: Vec2) -> Option<GenericSpot> {
    generic_hit(table, p).or_else(|| {
        let board = GenericBoard::new(&table.game, generic_layout(table));
        let zone = drop_targets::shared_at(table, &board, held?, p)?;
        let index = table.game.zone(zone).len().saturating_sub(1);
        Some(GenericSpot { zone, index })
    })
}

/// A right click sends the card under the pointer on its way, where allowed.
fn shared_right_click(active: &mut GenericTable, mouse: Vec2, look: Appearance) -> bool {
    generic_hit(active, mouse).is_some_and(|spot| {
        let home = look.right_foundation.unwrap_or(active.safe_home());
        active.begin_command();
        active.quick_move_at(spot, home, look.right_tableau)
    })
}

fn shared_click(
    active: &mut GenericTable,
    spot: GenericSpot,
    mouse: Vec2,
    clicks: &mut table_input::Clicks,
    look: Appearance,
) {
    if look.input == InputStyle::Drag && active.needs_drag(spot) {
        return;
    }
    active.begin_command();
    let exact = generic_hit(active, mouse) == Some(spot);
    let single = look.input != InputStyle::Drag
        && look.single
        && clicks.is_click()
        && exact
        && active.selected.is_none();
    let double = clicks.finish(spot, exact, active.selected == Some(spot));
    if !double
        || !active.quick_move_at(
            spot,
            look.double_foundation.unwrap_or_else(|| active.safe_home()),
            look.double_tableau,
        )
    {
        active.activate(spot);
        if single && active.selected == Some(spot) {
            if let Some(target) = active.only_target() {
                active.activate(target);
                clicks.committed();
            }
        }
    }
}

/// A same-pile pairing drag must never turn into a single-card removal,
/// including a quick drag whose held card has not been painted yet.
fn generic_release_is_click(
    table: &GenericTable,
    origin: Option<Vec2>,
    mouse: Vec2,
    was_held: bool,
) -> bool {
    let slipped = |point: Vec2| point.distance(mouse) <= 3. * table_input::DRAG_DISTANCE;
    // Where a click makes the whole move, one that slips a little still counts.
    if was_held && table.plays_on_press() {
        return origin.is_some_and(slipped);
    }
    !was_held
        && (table.game.spec().pair.is_none()
            || origin.is_some_and(|point| point.distance(mouse) <= table_input::DRAG_DISTANCE))
}

/// The cards a drag from `spot` carries, at their resting places.
fn generic_held(table: &GenericTable, spot: GenericSpot, press: Vec2) -> Option<held::Held> {
    let (zone, from) = table.lift(spot)?;
    let count = if table.lifts_alone(spot) {
        1
    } else {
        usize::MAX
    };
    let rects = GenericBoard::new(&table.game, generic_layout(table)).card_rects(&table.game, zone);
    let lifted: Vec<_> = table.game.zone(zone)[from..]
        .iter()
        .zip(rects.get(from..)?)
        .take(count)
        .map(|(state, &rect)| (state.card, rect))
        .collect();
    held::Held::lift(held::Source::Zone(zone, from), press, &lifted)
}

/// Keep dragging the lifted cards under the pointer, lifting them first once
/// the press has moved far enough to be a drag.
fn drag_held(
    previous: Option<held::Held>,
    press: Option<Vec2>,
    pointer: Vec2,
    lift: impl FnOnce(Vec2) -> Option<held::Held>,
) -> Option<held::Held> {
    let press = press.filter(|p| p.distance(pointer) > table_input::DRAG_DISTANCE)?;
    let mut lifted = previous.or_else(|| lift(press))?;
    lifted.follow(pointer);
    Some(lifted)
}

/// Secondary input is allowed only on an unobstructed, idle board.
fn right_click_allowed(pressed: bool, overlay: bool, gesture_busy: bool, dealing: bool) -> bool {
    pressed && !overlay && !gesture_busy && !dealing
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Auto,
    Finish,
    Undo,
    Redo,
    Restart,
    New,
    Rules,
}
const BTNS: [(Action, &str, f32, f32); 6] = [
    (
        Action::Redo,
        "Redo (Ctrl+Y)",
        chrome::Tool::Redo.rect().x,
        chrome::Tool::Redo.rect().w,
    ),
    (
        Action::Finish,
        "Finish (F8)",
        chrome::Tool::Finish.rect().x,
        chrome::Tool::Finish.rect().w,
    ),
    (
        Action::Auto,
        "Auto: off (F7)",
        chrome::Tool::Auto.rect().x,
        chrome::Tool::Auto.rect().w,
    ),
    (
        Action::Undo,
        "Undo (U)",
        chrome::Tool::Undo.rect().x,
        chrome::Tool::Undo.rect().w,
    ),
    (
        Action::Restart,
        "Replay (R)",
        chrome::Tool::Replay.rect().x,
        chrome::Tool::Replay.rect().w,
    ),
    (
        Action::New,
        "New (N)",
        chrome::Tool::New.rect().x,
        chrome::Tool::New.rect().w,
    ),
];
const RULES_BUTTON: (Action, &str, f32, f32) = (
    Action::Rules,
    "",
    chrome::Tool::Draw.rect().x,
    chrome::Tool::Draw.rect().w,
);
fn button_rect(x: f32, w: f32) -> Rect {
    Rect::new(x, chrome::Tool::New.rect().y, w, chrome::HEIGHT)
}
/// End a frame, drawing any open menu above the game first.
async fn present() {
    win_dialog::draw();
    chrome::draw_menu(pointer());
    next_frame().await
}
fn pointer() -> Vec2 {
    let (x, y) = mouse_position();
    Viewport::new(vec2(screen_width(), screen_height()), vec2(W, H)).pointer(vec2(x, y))
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum AutoIndicator {
    Off,
    On,
    Paused,
}

impl AutoIndicator {
    fn new(enabled: bool, running: bool) -> Self {
        match (enabled, running) {
            (false, _) => Self::Off,
            (true, true) => Self::On,
            (true, false) => Self::Paused,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Off => "Auto: off",
            Self::On => "Auto: on",
            Self::Paused => "Paused",
        }
    }
}

/// Draw the toolbar buttons a game offers. A pending confirmation highlights its button.
fn redo_pressed() -> bool {
    use KeyCode::*;
    (is_key_down(LeftControl) || is_key_down(RightControl))
        && (is_key_pressed(chrome::Tool::Redo.code())
            || (crate::toolkit::keys::shift() && is_key_pressed(chrome::Tool::Undo.code())))
}
fn toolbar(
    can_redo: bool,
    tools: &[chrome::Tool],
    confirm: Option<Action>,
    auto: AutoIndicator,
    finishing: bool,
    draw: Option<DrawProfile>,
) {
    use chrome::Tool;
    let mouse = pointer();
    for &tool in tools {
        let pending = match tool {
            Tool::New => confirm == Some(Action::New),
            Tool::Replay => confirm == Some(Action::Restart),
            Tool::Undo => confirm == Some(Action::Undo),
            Tool::Finish => confirm == Some(Action::Finish),
            Tool::Auto => confirm == Some(Action::Auto),
            Tool::Draw => confirm == Some(Action::Rules),
            _ => false,
        };
        let label = if pending {
            Some("Confirm?")
        } else {
            match tool {
                Tool::Auto => Some(auto.label()),
                Tool::Finish if finishing => Some("Stop"),
                Tool::Draw => Some(match draw {
                    Some(DrawProfile::Three) => "Draw 3",
                    _ => "Draw 1",
                }),
                _ => None,
            }
        };
        if tool == Tool::Redo && !can_redo {
            chrome::disabled(tool);
            continue;
        }
        chrome::note_shown(tool);
        chrome::button(
            tool,
            label,
            pending || (tool == Tool::Auto && auto != AutoIndicator::Off),
            mouse,
        );
    }
}
fn cycle_appearance(look: &mut Appearance, index: usize) {
    preview_choice(look, index, false);
    persist_appearance(*look);
}
fn preview_choice(look: &mut Appearance, index: usize, back: bool) {
    match index {
        0 => look.table = look.table.next(),
        1 => look.face = look.face.next(),
        2 => look.back = look.back.next(),
        11 => {
            *look = Appearance {
                own: look.own,
                ..Appearance::default()
            }
        }
        _ => {
            appearance_panel::step(look, index, back);
        }
    }
}

fn persist_appearance(look: Appearance) {
    look.publish();
    if let Err(error) = look.save() {
        eprintln!("Could not save appearance: {error}");
    }
}

const MODE_RECT: Rect = chrome::Tool::Change.rect();
const HISTORY_RECT: Rect = chrome::Tool::History.rect();
const HELP_RECT: Rect = chrome::Tool::Help.rect();

fn shortcut_button(rect: Rect, label: &str, size: f32, mouse: Vec2) {
    dialog_style::button(rect, label, size, false, false, mouse);
}

fn shortcut(pressed: bool, filtered_click: bool, mouse: Vec2, rect: Rect) -> bool {
    pressed || (filtered_click && rect.contains(mouse))
}
/// The outcome of the last action, then where focus is now.
fn said(message: &str, announcement: String) -> String {
    // "Moved." or "Stock played." add nothing to a sentence that names the move.
    if message.is_empty() || solgame_app::announcer::tells_of_a_move(&announcement) {
        announcement
    } else {
        format!("{message} {announcement}")
    }
}

/// Whether to ask before another deal replaces `game`. A won deal is over, so
/// nothing is lost with it.
fn asks_before_leaving(game: &RuleGame) -> bool {
    appearance::confirm_abandon() && !game.is_won()
}

/// Only New may skip the abandon prompt when no move is left. Use the engine
/// outcome rather than the advisory stuck banner: a stock recycle can still be
/// legal.
fn replacement_allowed(game: &RuleGame, action: Action, confirm: Option<Action>) -> bool {
    confirm == Some(action)
        || !asks_before_leaving(game)
        || (action == Action::New && game.outcome() == GenericOutcome::Stuck)
}
fn generic_layout(active: &GenericTable) -> solgame_app::board::BoardLayout {
    GenericBoard::layout_for_game(&active.game)
}

#[derive(Default)]
struct Hints {
    position: Option<RuleGame>,
    actions: Vec<EngineAction>,
    index: usize,
    /// Asked for by the last command, so a screen reader says it.
    #[cfg(screen_reader)]
    fresh: bool,
}
impl Hints {
    fn clear(&mut self) {
        *self = Self::default();
    }
    fn update(&mut self, request: bool, game: &RuleGame) {
        if self.position.as_ref().is_some_and(|p| p != game) {
            self.clear();
        }
        if request {
            if self.position.is_none() {
                self.position = Some(game.clone());
                self.actions = solgame_core::engine::assist::hints(game);
            } else if !self.actions.is_empty() {
                self.index = (self.index + 1) % self.actions.len();
            }
        }
    }
    fn render(
        &mut self,
        request: bool,
        game: &RuleGame,
        layout: solgame_app::board::BoardLayout,
        waste: Option<Rect>,
    ) {
        self.update(request, game);
        #[cfg(screen_reader)]
        {
            self.fresh |= request;
        }
        if self.position.is_none() {
            return;
        }
        if let Some(&hint) = self.actions.get(self.index) {
            draw_hint(game, layout, waste, hint);
        }
        chrome::message(self.message(game));
    }

    /// The hint in words, until the next command.
    #[cfg(screen_reader)]
    fn spoken(&self, game: &RuleGame) -> Option<String> {
        if !self.fresh || self.position.as_ref() != Some(game) {
            return None;
        }
        let hint = self.actions.get(self.index);
        hint.and_then(|&hint| solgame_app::announcer::hint_phrase(game, hint))
            .or_else(|| Some(self.message(game).into()))
    }

    /// How to play the hint shown, or why there is none.
    fn message(&self, game: &RuleGame) -> &'static str {
        let Some(&hint) = self.actions.get(self.index) else {
            return if game.spec().is_memory() {
                "No hints here: finding the pairs from memory is the game."
            } else {
                "No legal moves left."
            };
        };
        if hint == EngineAction::Fill {
            "Hint: Fill the grid (D)."
        } else if matches!(hint, EngineAction::RemoveGroup(_)) {
            "Hint: select the marked cards, then click Discard or press Enter."
        } else if matches!(hint, EngineAction::TurnLastReserve(_)) {
            "Hint: turn up the marked card."
        } else if hint == EngineAction::Redeal && game.spec().turns_down() {
            "Hint: Put every top card at the bottom (D)."
        } else if hint == EngineAction::Redeal && game.spec().rotations.is_some() {
            "Hint: Bring every bottom card to the top (D)."
        } else if hint == EngineAction::Redeal {
            "Hint: Redeal the loose cards (D)."
        } else if matches!(hint, EngineAction::ExtractBuried { from, to, .. } if from == to) {
            "Hint: once in the game, bring the marked card to the top of its fan."
        } else if matches!(hint, EngineAction::ExtractBuried { .. }) && game.spec().loose_reserves {
            "Hint: select the marked card in the reserve, then its foundation."
        } else if matches!(hint, EngineAction::ExtractBuried { .. })
            && game.spec().course == Some(Course::BothEnds)
        {
            "Hint: select the first card of the marked column, then its foundation."
        } else if matches!(hint, EngineAction::ExtractBuried { .. }) && game.spec().open_pack_row()
        {
            "Hint: select the marked card in the open pack, then its foundation."
        } else if matches!(hint, EngineAction::ExtractBuried { .. }) {
            "Hint: select the buried card, then its destination to use your draw."
        } else if matches!(hint, EngineAction::Draw | EngineAction::DealRow) {
            "Hint: use the stock."
        } else {
            "Hint: press H again for another move."
        }
    }
}

/// Opening order follows visible destinations row-by-row. Slots are used
/// rather than card identity, so multiple copies never alias one another.
fn generic_deal_piles(game: &RuleGame, board: &GenericBoard) -> (Vec<ZoneId>, Vec<usize>) {
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let mut piles: Vec<_> = (host::BoardView { game, board })
        .piles()
        .filter(|pile| !pile.rects.is_empty() && role(pile.zone) != ZoneRole::Stock)
        .map(|pile| (pile.zone, pile.rects.len()))
        .collect();
    // Cards that start in a free cell are dealt after the columns.
    piles.sort_by_key(|&(zone, _)| role(zone) == ZoneRole::Cell);
    piles.into_iter().unzip()
}

/// Start what the last board changes ask for beyond the card glides.
fn animate_table(active: &mut GenericTable, motion: &mut DealMotion, reduced_motion: bool) {
    let motions = active.take_motions();
    let board = GenericBoard::new(&active.game, generic_layout(active));
    let counter = board.counts_completed_runs();
    if counter && motions.contains(&TableMotion::StockRow) {
        motion.begin_spider_stock_row(reduced_motion);
    }
    run_clear::allow(!(reduced_motion || motion.active()));
    for change in motions {
        match change {
            TableMotion::Reverted => run_clear::clear(),
            TableMotion::Swept(run) if counter => run_clear::queue(
                board.swept_rects(&run),
                spider::completed_runs_dest(),
                get_time(),
            ),
            _ => {}
        }
    }
}

// Miniquad reports X11 FocusOut/FocusIn as minimized/restored.
struct WindowInput {
    focused: bool,
    question: bool,
}

impl macroquad::miniquad::EventHandler for WindowInput {
    fn update(&mut self) {}
    fn draw(&mut self) {}

    fn char_event(&mut self, character: char, _: macroquad::miniquad::KeyMods, repeat: bool) {
        // This is a copy of the layout-translated event. The text-input queue
        // belongs to the field that has focus, never to the global shortcut.
        self.question |= self.focused && character == '?' && !repeat;
    }

    fn window_minimized_event(&mut self) {
        self.focused = false;
        self.question = false;
    }

    fn window_restored_event(&mut self) {
        self.focused = true;
    }
}

/// Keep the board-only hidden-header mask out of the independently projected library.
fn routed_left_presses(
    press: bool,
    menu_consumed: bool,
    toolbar: bool,
    board_y: f32,
) -> (bool, bool) {
    let modal_press = press && !menu_consumed;
    (
        modal_press && (toolbar || board_y >= chrome::HEADER),
        modal_press,
    )
}

const FORGETS_TURNS: &str =
    "You have turned more cards since that save, and they cannot be unseen.";

/// A saved deal replayed and ready to take the table.
struct PreparedCheckpoint(GenericTable);

impl PreparedCheckpoint {
    fn load(
        store: &Store,
        history: &std::io::Result<History>,
        unrecorded_win: bool,
    ) -> Result<Self, String> {
        let saved = store
            .load()
            .map_err(|e| e.to_string())?
            .ok_or("No local checkpoint found")?;
        Self::prepare(saved, history, unrecorded_win)
    }
    fn prepare(
        save: solgame_core::engine::save::SaveGame,
        history: &std::io::Result<History>,
        unrecorded_win: bool,
    ) -> Result<Self, String> {
        if unrecorded_win {
            return Err("A win could not be recorded this session".into());
        }
        let history = history.as_ref().map_err(ToString::to_string)?;
        GenericTable::from_save(save, history)
            .map(Self)
            .map_err(|e| e.to_string())
    }

    /// Whether this would take back turns of the memory game on the table, which
    /// has no undo for the same reason.
    fn forgets_turns(&self, table: &GenericTable) -> bool {
        table.game.spec().is_memory()
            && self.0.attempt_state().0 == table.attempt_state().0
            && self.0.game.move_count() < table.game.move_count()
    }

    fn install(self, table: &mut GenericTable) {
        // A replayed deal must not announce its last replayed move as new.
        solgame_app::announcer::forget_moves();
        let scoring = table.next_scoring();
        *table = self.0;
        table.set_next_scoring(scoring);
    }
}

fn abandoned_on_replacement(
    previous: Option<(AttemptId, Option<Win>)>,
    current: Option<(AttemptId, Option<Win>)>,
) -> Option<Win> {
    let (previous, record) = previous?;
    if current.is_some_and(|(current, _)| current == previous) {
        return None;
    }
    record
}

/// Whether help was used in the deal being played. If that cannot be read the
/// deal is not praised for something it may not have done.
fn is_helped(history: &std::io::Result<History>, deal: &Win) -> bool {
    history.as_ref().is_ok_and(|store| match store.helped() {
        Ok(helped) => helped.covers(deal, None),
        Err(error) => {
            eprintln!("Could not read which deals were helped: {error}");
            true
        }
    })
}

fn save_win(history: &std::io::Result<History>, win: Win, reduced_motion: bool) -> bool {
    let before = history
        .as_ref()
        .ok()
        .and_then(|store| store.summary().ok())
        .map(|summary| summary.for_variant(win.deal.variant));
    let saved = history
        .as_ref()
        .map_err(ToString::to_string)
        .and_then(|store| store.record(win).map_err(|error| error.to_string()));
    let ok = saved.is_ok();
    let recorded = matches!(saved, Ok(true));
    if let Err(error) = saved {
        eprintln!("Could not save local game history: {error}");
    }
    win_dialog::set_celebrating(!reduced_motion);
    let helped = is_helped(history, &win);
    let how = win_dialog::Saved {
        before,
        saved: ok,
        recorded,
        series: series::note_win(&win, helped),
        helped,
        warned: history
            .as_ref()
            .is_ok_and(|store| store.is_warned(win.attempt)),
    };
    win_dialog::open(win, how);
    ok
}

fn checkpoint_message(message: &str) {
    chrome::message(message);
}

/// The games that had the Klondike table: they offer Finish, the other draw
/// and the switch to FreeCell.
fn klondike_family(game: &RuleGame) -> bool {
    use solgame_core::engine::klondike::*;
    // The player's own rules of one of these games belong to it.
    let id = game.spec().id.as_str();
    [
        KLONDIKE_DRAW1,
        KLONDIKE_DRAW3,
        VEGAS_DRAW1,
        VEGAS_DRAW3,
        THOUGHTFUL,
        WHITEHEAD,
        EASTHAVEN,
        YUKON,
        RUSSIAN,
    ]
    .contains(&id.split_once("--").map_or(id, |(base, _)| base))
}

/// Carry out a board command. A deal is only replaced once its command is
/// confirmed; true when that put a new one on the table.
fn command(active: &mut GenericTable, action: Action, confirm: &mut Option<Action>) -> bool {
    // Any other command ends a Finish run, even one the player then cancels.
    if action != Action::Finish {
        active.stop_finish();
    }
    match action {
        Action::Auto => host::TableCommand::Auto.apply(active),
        Action::Undo => {
            host::TableCommand::Undo.apply(active);
            *confirm = None;
        }
        Action::Redo => {
            host::TableCommand::Redo.apply(active);
            *confirm = None;
        }
        Action::Finish => {
            active.toggle_finish();
            *confirm = None;
        }
        // The other draw would take the place of its own saved deal.
        Action::Rules
            if *confirm != Some(action)
                && appearance::confirm_abandon()
                && view_options::current().autosave
                && autosave::has_save(
                    SpecGame::klondike(draw_after(active, action)),
                    active.next_scoring(),
                ) =>
        {
            *confirm = Some(action);
        }
        _ if replacement_allowed(&active.game, action, *confirm) => {
            replace_deal(active, action);
            *confirm = None;
            return true;
        }
        _ => *confirm = Some(action),
    }
    false
}

/// How many cards Klondike draws once `action` has replaced the deal.
fn draw_after(active: &GenericTable, action: Action) -> DrawProfile {
    match (action, active.klondike_draw()) {
        (Action::New, _) => appearance::default_draw(),
        (Action::Rules, Some(DrawProfile::One)) => DrawProfile::Three,
        (Action::Rules, _) => DrawProfile::One,
        (_, current) => current.unwrap_or(DrawProfile::One),
    }
}

/// Replace the deal on the board: New, Replay, or the other Klondike draw.
fn replace_deal(active: &mut GenericTable, action: Action) {
    let draw = draw_after(active, action);
    let mode = if action == Action::Restart {
        active.scoring_mode()
    } else {
        active.next_scoring()
    };
    let current = active.game.seed();
    let seed = if action == Action::Restart {
        current
    } else {
        deal_picker::random_deal(Some(current))
    };
    let auto = active.autoplay_enabled();
    *active = active
        .deal_again(seed, draw, mode)
        .expect("registered shared game");
    active.inherit_autoplay(auto, true);
}
use solgame_app::host::{self, shared_keys, CheckpointCommand, Dialogs};

fn shared_auto_key(
    pressed: impl Fn(KeyCode) -> bool,
    pressed_count: usize,
    left_down: bool,
) -> bool {
    pressed_count == 1 && pressed(chrome::Tool::Auto.code()) && !left_down
}

/// At most one game action per keyboard frame, including simultaneous presses.
/// Display and grouping identity of the window on Linux; a desktop entry should
/// use the same value as `StartupWMClass`.
const APP_ID: &str = "Solgame";

fn settings() -> Conf {
    let (window_width, window_height) = window_size::initial_size();
    Conf {
        window_title: "Solgame".to_owned(),
        window_width,
        window_height,
        window_resizable: true,
        high_dpi: true,
        icon: Some(app_icon::for_window()),
        platform: macroquad::miniquad::conf::Platform {
            // X11 WM_CLASS and Wayland app_id: what panels, docks and task switchers
            // show and group by. Miniquad's default is "miniquad-application".
            linux_wm_class: APP_ID,
            linux_backend: if std::env::var_os("DISPLAY").is_none()
                && std::env::var_os("WAYLAND_DISPLAY").is_some()
            {
                macroquad::miniquad::conf::LinuxBackend::WaylandOnly
            } else {
                macroquad::miniquad::conf::LinuxBackend::X11WithWaylandFallback
            },
            ..Default::default()
        },
        ..Default::default()
    }
}
fn start_seed() -> u64 {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--seed" {
            if let Some(seed) = args.next().and_then(|v| v.parse().ok()) {
                return seed;
            }
        }
    }
    deal_picker::random_deal(None)
}
/// The patience on the board, from whichever table is active.
/// Give a fresh deal the Auto choice the player's policy asks for (#506).
fn apply_auto_policy(table: &mut GenericTable, session_auto: &mut bool) {
    let patience = catalog_for_table(table);
    let current = table.autoplay_enabled();
    if let Some(wanted) = auto_policy::change_for_new_deal(patience.id(), current) {
        *session_auto = wanted;
        table.inherit_autoplay(wanted, true);
    }
}

fn replace_catalog_deal(table: &mut GenericTable, variant: SpecGame) {
    let seed = deal_picker::random_deal(Some(table.game.seed()));
    launch_deal(table, variant, seed);
}

/// The active deal in the generic save format, whichever table holds it.
fn current_save(table: &GenericTable) -> Result<solgame_core::engine::save::SaveGame, String> {
    table.save().map_err(|e| e.to_string())
}

/// The deal a browser must keep while it is played: unfinished, with moves.
#[cfg(target_arch = "wasm32")]
fn open_deal(table: &GenericTable) -> Option<Result<solgame_core::engine::save::SaveGame, String>> {
    let open = table.game.outcome() == GenericOutcome::Playing && table.attempt_state().1.is_some();
    open.then(|| current_save(table))
}

/// Result of switching games with automatic per-game saves.
#[derive(Debug, Default, PartialEq, Eq)]
struct SwitchOutcome {
    /// The deal being left was stored in its game's slot (so it is not abandoned).
    saved: bool,
    /// A stored deal of the target game was resumed instead of a fresh one.
    resumed: bool,
}

/// Per-deal UI and history state shared by the catalog and series entry points.
#[derive(Default)]
struct DealSwitchUi {
    open_attempt: deal_ledger::OpenAttempt,
    confirm: Option<Action>,
    cascade: victory::PileCascade,
    history_save_failed: bool,
    next_auto: f64,
}

impl DealSwitchUi {
    fn finish_switch(
        &mut self,
        switched: SwitchOutcome,
        table: &mut GenericTable,
        deal_motion: &mut DealMotion,
        session_auto: &mut bool,
        reduced_motion: bool,
        now: f64,
    ) {
        // A stored outgoing attempt was not abandoned. Otherwise leave it for
        // the next frame to compare with the newly installed attempt.
        if switched.saved {
            self.open_attempt = None;
        }
        // Keep the player's Auto setting, but never arm Auto or replay the
        // opening deal animation on a resumed board.
        table.inherit_autoplay(*session_auto, !switched.resumed);
        if switched.saved && !switched.resumed {
            // The ledger sees no replaced deal, so it would not ask the policy.
            apply_auto_policy(table, session_auto);
        }
        deal_motion.begin(reduced_motion || switched.resumed);
        card_flight::with(|f| f.reset());
        self.confirm = None;
        self.cascade = victory::PileCascade::default();
        self.history_save_failed = false;
        self.next_auto = now + 0.22;
    }
}

/// Switch to `variant`. A different game keeps the deal in progress in its own
/// slot and resumes the target game's slot when one exists; choosing the game
/// already on the table starts a fresh deal as before.
#[allow(clippy::too_many_arguments)]
fn switch_game_with_autosave(
    table: &mut GenericTable,
    variant: SpecGame,
    history: &std::io::Result<History>,
    unrecorded_win: bool,
    slot: &dyn Fn(&str) -> std::io::Result<Store>,
    resume: bool,
) -> Result<SwitchOutcome, String> {
    let mut outcome = SwitchOutcome::default();
    let target = autosave::id(variant, table.next_scoring());
    let active = &table.game;
    let same = target == active.spec().id.as_str();
    let (attempt, open) = table.attempt_state();
    let unfinished = active.outcome() == GenericOutcome::Playing && open.is_some();
    if !same && unfinished {
        let save = current_save(table)?;
        let store = slot(save.deal.game.as_str()).map_err(|e| e.to_string())?;
        autosave::keep(&store, &save)?;
        outcome.saved = true;
    }
    let store = slot(target).map_err(|e| e.to_string())?;
    if resume && same {
        if let Some(saved) = autosave::read(&store, target)? {
            outcome.resumed = true;
            if open.is_some() && autosave::holds(&saved, attempt) {
                // Continued at launch, which leaves its save in the slot.
                return Ok(outcome);
            }
            let ready = PreparedCheckpoint::prepare(saved, history, unrecorded_win)?;
            if unfinished {
                // The two deals change places.
                autosave::keep(&store, &current_save(table)?)?;
                outcome.saved = true;
            } else {
                store.clear().map_err(|e| e.to_string())?;
            }
            ready.install(table);
            return Ok(outcome);
        }
    } else if resume {
        if let Some(saved) = autosave::take(&store, target, history, unrecorded_win)? {
            saved.install(table);
            outcome.resumed = true;
            return Ok(outcome);
        }
    } else if let Err(e) = autosave::discard(&store, target) {
        eprintln!("Unreadable save preserved: {e}");
    }
    replace_catalog_deal(table, variant);
    Ok(outcome)
}

/// Whether starting `play` would throw away a deal that the player has begun.
fn loses_a_deal(table: &GenericTable, play: series_dialog::Play, store_for: StoreFor) -> bool {
    begun_deal_lost(table, play)
        .or_else(|| saved_deal_lost(table, play, store_for))
        .is_some()
}

/// A deal that another one would replace for good. Its length is there because
/// a question about it no longer holds once the player has played on.
#[derive(Debug, PartialEq, Eq)]
struct LostDeal {
    attempt: Vec<u8>,
    moves: usize,
    game: SpecGame,
}

/// A choice that the player was asked about, and all that it would replace.
type AskedDeal = (past_deals::Launch, Vec<LostDeal>);

/// Whether `save` is the deal that `play` asks for. Klondike with and without a
/// score share a slot.
fn is_saved_deal(play: series_dialog::Play, save: &solgame_core::engine::save::SaveGame) -> bool {
    let scored = |mode| mode == solgame_core::scoring::Mode::Standard;
    save.deal.seed == play.seed
        && play
            .scoring
            .is_none_or(|mode| save.standard_score == scored(mode))
}

/// The deal on the table, if starting `play` would throw it away.
fn begun_deal_lost(table: &GenericTable, play: series_dialog::Play) -> Option<LostDeal> {
    let deal = table.progress().deal;
    let begun = table.game.outcome() == GenericOutcome::Playing && table.counts_as_played();
    let same_game = deal.variant == play.game;
    let kept = !same_game && view_options::current().autosave;
    (begun && !play.given_up && !kept && !(same_game && deal.seed == play.seed)).then(|| LostDeal {
        attempt: table.attempt_state().0.to_bytes().to_vec(),
        moves: table.game.move_count(),
        game: deal.variant,
    })
}

/// Another deal in the slot of the game, if starting `play` would replace it.
fn saved_deal_lost(
    table: &GenericTable,
    play: series_dialog::Play,
    store_for: StoreFor,
) -> Option<LostDeal> {
    let deal = table.progress().deal;
    let going_on = table.game.outcome() == GenericOutcome::Playing && table.counts_as_played();
    if !view_options::current().autosave
        || going_on && deal.variant == play.game && deal.seed == play.seed
    {
        return None;
    }
    let target = autosave::id(play.game, table.next_scoring());
    let saved = autosave::read(&store_for(target).ok()?, target).ok()??;
    // The deal on the table may also lie in its slot since the last start.
    let other = !is_saved_deal(play, &saved) && !autosave::holds(&saved, table.attempt_state().0);
    other.then_some(LostDeal {
        moves: saved.actions.len(),
        attempt: saved.attempt,
        game: play.game,
    })
}

/// Where the save of a game lies.
type StoreFor<'a> = &'a dyn Fn(&str) -> std::io::Result<Store>;

/// Put a deal from the past deals or the calendar on the table. An error is for
/// the message line. The first choice only asks if another deal would be lost:
/// `asked` holds the choice and that deal. `confirmed` says that the player has
/// already agreed to replace the deal on the table.
fn open_chosen_deal(
    table: &mut GenericTable,
    chosen: past_deals::Launch,
    confirmed: bool,
    asked: &mut Option<AskedDeal>,
    history: &std::io::Result<History>,
    unrecorded_win: bool,
    store_for: StoreFor,
) -> Result<Option<SwitchOutcome>, String> {
    let (game, seed, scoring) = chosen;
    let play = series_dialog::Play {
        game,
        seed,
        given_up: false,
        scoring,
    };
    let next = table.next_scoring();
    table.set_next_scoring(scoring.unwrap_or(next));
    let on_table = table.progress().deal;
    let begun = begun_deal_lost(table, play).filter(|_| !confirmed);
    let saved = saved_deal_lost(table, play, store_for);
    let lost: Vec<_> = begun.into_iter().chain(saved).collect();
    let again = confirmed || table.game.outcome() != GenericOutcome::Playing;
    let agreed = asked
        .take()
        .is_some_and(|(deal, before)| deal == chosen && before == lost);
    let result = if !lost.is_empty() && !agreed && appearance::confirm_abandon() {
        let title = lost[0].game.title();
        let deals = if lost.len() == 1 {
            format!("your unfinished {title} deal")
        } else {
            format!("both your unfinished {title} deals")
        };
        *asked = Some((chosen, lost));
        Err(format!(
            "This replaces {deals}. Choose the new deal again to go on."
        ))
    } else if again && on_table.variant == game && on_table.seed == seed {
        // From the start, not from where it is or was saved.
        launch_deal(table, game, seed);
        Ok(Some(SwitchOutcome::default()))
    } else {
        open_series_deal(table, play, history, unrecorded_win, store_for).map_err(|error| {
            eprintln!("Could not open the deal: {error}");
            "Could not open that deal. Your saved deals are unchanged.".into()
        })
    };
    table.set_next_scoring(next);
    result
}

/// Put a deal of a series on the table and keep the one that lies there, unless
/// it was given up. `None` if the deal is already being played.
fn open_series_deal(
    table: &mut GenericTable,
    play: series_dialog::Play,
    history: &std::io::Result<History>,
    unrecorded_win: bool,
    store_for: &dyn Fn(&str) -> std::io::Result<Store>,
) -> Result<Option<SwitchOutcome>, String> {
    let deal = table.progress().deal;
    let same_game = deal.variant == play.game;
    if same_game && deal.seed == play.seed && !table.game.is_won() && !play.given_up {
        return Ok(None);
    }
    let mut outcome = SwitchOutcome::default();
    if view_options::current().autosave {
        let slot = |id: &str| store_for(id).map_err(|error| error.to_string());
        let unfinished =
            table.game.outcome() == GenericOutcome::Playing && table.attempt_state().1.is_some();
        if unfinished && !same_game && !play.given_up {
            let save = current_save(table)?;
            autosave::keep(&slot(save.deal.game.as_str())?, &save)?;
            outcome.saved = true;
        }
        if play.given_up {
            // It may lie in its slot since the last start.
            let own = current_save(table)?.deal.game;
            let ended = table.attempt_state().0;
            autosave::discard_attempt(&slot(own.as_str())?, own.as_str(), ended)?;
        }
        let target = autosave::id(play.game, table.next_scoring());
        let store = slot(target)?;
        let waiting = autosave::read(&store, target).unwrap_or_else(|error| {
            eprintln!("Unreadable save: {error}");
            None
        });
        let won = |save: &solgame_core::engine::save::SaveGame| {
            let attempt = AttemptId::from_bytes(&save.attempt);
            let history = history.as_ref().ok();
            attempt
                .zip(history)
                .is_some_and(|(id, history)| matches!(history.get(id), Ok(Some(_))))
        };
        if waiting.is_some_and(|save| is_saved_deal(play, &save) && !won(&save)) {
            if let Some(saved) = autosave::take(&store, target, history, unrecorded_win)? {
                saved.install(table);
                outcome.resumed = true;
                return Ok(Some(outcome));
            }
        }
        if let Err(error) = autosave::discard(&store, target) {
            eprintln!("Unreadable save preserved: {error}");
        }
    }
    launch_deal(table, play.game, play.seed);
    Ok(Some(outcome))
}

fn catalog_for_table(active: &GenericTable) -> SpecGame {
    active.variant()
}

fn launch_deal(table: &mut GenericTable, game: SpecGame, seed: u64) {
    *table = new_table(game, seed, table.next_scoring());
}

fn new_table(game: SpecGame, seed: u64, scoring: solgame_core::scoring::Mode) -> GenericTable {
    use solgame_core::engine::klondike::{KLONDIKE_DRAW1, KLONDIKE_DRAW3};
    let id = game.id();
    let classic = |draw| GenericTable::classic(draw, seed, scoring);
    let mut table = match id {
        KLONDIKE_DRAW1 => classic(DrawProfile::One),
        KLONDIKE_DRAW3 => classic(DrawProfile::Three),
        _ => GenericTable::new(id, seed),
    }
    .expect("the game is registered");
    table.set_next_scoring(scoring);
    table
}

fn exit_requested() -> bool {
    if !chrome::Tool::Exit.available() {
        return false;
    }
    is_quit_requested()
        || ((is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
            && is_key_pressed(chrome::Tool::Exit.code()))
}

/// Store an unfinished deal in its game's slot, to be continued at the next
/// start. False if there is none.
fn keep_open_deal(table: &GenericTable) -> Result<bool, String> {
    if table.game.outcome() != GenericOutcome::Playing || table.attempt_state().1.is_none() {
        return Ok(false);
    }
    let save = current_save(table)?;
    let store = Store::for_game(save.deal.game.as_str()).map_err(|e| e.to_string())?;
    autosave::keep(&store, &save)?;
    autosave::remember(&save).map_err(|e| e.to_string())?;
    Ok(true)
}

/// What the player leaves behind on exit.
fn keep_for_next_start(table: &GenericTable) {
    if !view_options::current().autosave {
        return;
    }
    let kept = keep_open_deal(table).unwrap_or_else(|error| {
        eprintln!("Could not save on exit: {error}");
        false
    });
    if !kept {
        if let Err(error) = autosave::retire_readable_last() {
            eprintln!("Could not retire the previous startup record: {error}");
        }
    }
}

fn main() {
    #[cfg(all(feature = "tui", not(target_arch = "wasm32")))]
    if cfg!(not(feature = "window")) || std::env::args().skip(1).any(|arg| arg == "--tui") {
        if let Err(error) = tui::run() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }
    #[cfg(feature = "window")]
    macroquad::Window::from_config(settings(), window());
}

async fn window() {
    #[cfg(screen_reader)]
    let mut reader = screen_reader::Reader::new();
    #[cfg(target_arch = "wasm32")]
    solgame_app::files::load();
    // Before any setting, record or saved deal is read.
    let imported = solgame_app::backup::Folders::for_user()
        .ok()
        .and_then(|folders| folders.apply_staged())
        .map(backup_dialog::report);
    art::load_fonts();
    view_options::load();
    #[cfg(target_os = "linux")]
    std::thread::spawn(|| app_icon::show(APP_ID));
    let monitor = window_size::Monitor::watch(APP_ID);
    motion_speed::load();
    spacing_setting::load();
    catalog::load_own_rules();
    auto_policy::load();
    series::load();
    prevent_quit();
    let mut look = Appearance::load();
    statistics::begin_session();
    let history = History::for_user();
    let subscriber = macroquad::input::utils::register_input_subscriber();
    let mut window = WindowInput {
        focused: true,
        question: false,
    };
    let explicit_seed = std::env::args().skip(1).any(|arg| arg == "--seed");
    let mut audio = sound::Player::load();
    let mut table = GenericTable::classic(look.draw, start_seed(), look.scoring)
        .expect("Klondike is a registered game");
    let cli_reduced_motion = std::env::args().any(|arg| arg == "--reduced-motion");
    let mut quiet_resume = false;
    if !explicit_seed {
        #[cfg(not(target_arch = "wasm32"))]
        let last = autosave::restore_last(view_options::current().autosave, &history);
        #[cfg(target_arch = "wasm32")]
        let last =
            autosave::TableFile::for_user().restore(view_options::current().autosave, &history);
        if let Ok(Some(saved)) = last {
            saved.install(&mut table);
            quiet_resume = true;
        } else {
            let failed = last.err().map(|error| {
                eprintln!("Could not restore the last game: {error}");
                "Could not resume the last deal. Its saved file was left untouched.".into()
            });
            let start = StartScreen {
                window: &mut window,
                subscriber,
                #[cfg(screen_reader)]
                reader: &mut reader,
                look: &mut look,
                table: &mut table,
                audio: &mut audio,
                history: &history,
                monitor: &monitor,
                reduced_motion: cli_reduced_motion,
                notice: failed.or_else(|| imported.clone()),
                asked: None,
            };
            match start.run().await {
                Start::Fresh => {}
                Start::Resumed => quiet_resume = true,
                Start::Quit => return,
                Start::Restart => return solgame_app::platform::restart(),
            }
        }
    }
    let mut generic_down = None::<(GenericSpot, Vec2)>;
    let mut switching = false;
    let mut replaces_freecell = false;
    let mut dialog = None::<Dialog>;
    let mut reduced_motion = cli_reduced_motion;
    let mut deal_ui = DealSwitchUi::default();
    let mut deal_motion = DealMotion::default();
    let mut deal_pointer = DealPointer::default();
    let mut foundation_motion = FoundationMotion::default();

    if !quiet_resume {
        deal_motion.begin(reduced_motion || look.reduced_motion);
    }
    card_flight::with(|f| f.reset());
    let mut keys = false;
    let checkpoint_store = Store::for_user();
    let mut dialogs = Dialogs::new(host::WindowId(1));
    let lost = [
        (look.table == table_theme::TableTheme::Picture, Place::Table),
        (look.back == art::BackTheme::Picture, Place::Back),
    ]
    .into_iter()
    .any(|(used, place)| used && own_picture::current(place).is_none());
    let lost_faces = matches!(look.face, art::FaceTheme::Own(place) if !own_faces::has(place));
    let mut checkpoint_status = imported.or_else(|| {
        if lost_faces {
            return Some("Your card faces are missing or damaged. Add them again.".into());
        }
        lost.then(|| "Your picture is missing or damaged. Choose it again under Options.".into())
    });
    let mut restart = false;
    let mut unrecorded_win = false;
    let mut open_cards = None::<(AttemptId, RuleGame)>;
    let mut session_auto = look.auto_move;
    table.inherit_autoplay(session_auto, !quiet_resume);
    if !quiet_resume {
        apply_auto_policy(&mut table, &mut session_auto);
    }
    let mut clicks = table_input::Clicks::default();
    let mut overview = card_overview::Overview::default();
    let mut asked_deal = None;
    let mut bookmark = menu_frame::Bookmark::default();
    let mut ledger = deal_ledger::Ledger::new(quiet_resume);
    let mut lost_warning = lost_warning::Watch::default();
    let mut hints = Hints::default();
    #[cfg(target_arch = "wasm32")]
    let mut table_file = autosave::TableFile::for_user();
    loop {
        art::begin_card_frame();
        if restart && cfg!(target_arch = "wasm32") {
            restart = false;
            solgame_app::platform::restart();
        }
        if restart || exit_requested() {
            break;
        }
        clipboard::settle(&mut checkpoint_status);
        #[cfg(target_arch = "wasm32")]
        {
            view_options::sync_fullscreen();
            let deal = table_file.update(
                open_deal(&table),
                window.focused,
                view_options::current().autosave,
            );
            let note = matches!(&dialog, Some(Dialog::Play(open)) if open.unsaved());
            use solgame_app::platform::{closing, Closing};
            closing(if note { Closing::Loses } else { deal });
        }
        macroquad::input::utils::repeat_all_miniquad_input(&mut window, subscriber);
        // Consume once each frame, including frames dispatched to another
        // modal. Typing in a field cannot open Help later after that field closes.
        let question = std::mem::take(&mut window.question);
        let timing = dialogs.begin_frame(window.focused, get_time(), get_frame_time());
        let pending_checkpoint = dialogs.pending().map(|d| d.command);
        let pause = dialog.is_some()
            || !dialogs.board_enabled(window.focused)
            || deal_ui.confirm.is_some()
            || switching;
        #[cfg(screen_reader)]
        let command = table.take_command();
        #[cfg(screen_reader)]
        {
            hints.fresh &= !command;
        }
        #[cfg(screen_reader)]
        reader.update(window.focused, command, || {
            use screen_reader::View;
            let title = if let Some(open) = &dialog {
                open.title()
            } else if deal_ui.confirm.is_some() {
                // It stands on the message line, and the toolbar still answers.
                table.clear_feedback();
                return View::Board("Repeat the command to confirm or Esc to cancel.".into());
            } else if win_dialog::is_open() {
                Some("You won!")
            } else {
                pending_checkpoint
                    .map(|command| command.prompt())
                    .or_else(chrome::open_title)
            };
            let Some(title) = title else {
                let text = table.announcement();
                return View::Board(
                    if table.game.outcome() == GenericOutcome::Won && !text.contains("You won") {
                        format!("You won! {text}")
                    } else if lost_warning::showing() {
                        said(lost_warning::TEXT, text)
                    } else if let Some(status) = &checkpoint_status {
                        status.clone()
                    } else if let Some(hint) = hints.spoken(&table.game) {
                        hint
                    } else {
                        said(table.message, text)
                    },
                );
            };
            table.clear_feedback();
            View::Dialog(title)
        });
        let stuck = (table.game.outcome() == GenericOutcome::Stuck).then(|| table.progress());
        lost_warning.frame(
            look.show_stuck && look.warn_lost && stuck.is_none(),
            pause,
            &table.game,
            table.progress(),
            &history,
            || said(table.message, table.announcement()),
        );
        // A preview of a win animation costs no time.
        table.set_clock_paused(pause || stuck.is_some() || deal_ui.cascade.active());
        if pause || stuck.is_some() {
            table.advance_autoplay(timing.now, true);
        }
        let active_variant = catalog_for_table(&table);
        if matches!(&dialog, Some(Dialog::PastDeals(open)) if open.shows_statistics()) {
            ledger.forget_total(); // The records may be reset.
        }
        ledger.frame(
            &mut table,
            &mut deal_ui.open_attempt,
            stuck,
            &history,
            &mut session_auto,
            &mut audio,
        );
        if let Some(Dialog::Practice(example)) = &mut dialog {
            if example.frame(look, window.focused) {
                dialog = None;
            }
            next_frame().await;
            continue;
        }
        look.publish();
        reduced_motion = cli_reduced_motion || look.reduced_motion;
        if !matches!(dialog, Some(Dialog::Help(_))) {
            viewport::scroll();
        }
        viewport::limit_for(monitor.pixels_per_mm(screen_dpi_scale()));
        let client = vec2(screen_width(), screen_height());
        let viewport = Viewport::new(client, vec2(W, H));
        solgame_app::board::set_index_strip(
            art::index_share(look.face),
            client.x / viewport::projected().w,
        );
        set_camera(&viewport.camera());
        let (mx, my) = mouse_position();
        let cursor = vec2(mx, my);
        let mouse = viewport.pointer(cursor);
        if let Some(Dialog::Demo(running)) = &mut dialog {
            if running.frame(look, mouse, window.focused, reduced_motion) {
                dialog = None;
            }
            next_frame().await;
            continue;
        }
        let victory_busy = deal_ui.cascade.active();
        win_dialog::set_celebrating(victory_busy);
        if pause || is_key_pressed(KeyCode::Escape) {
            hints.clear();
        }
        let raw_press = is_mouse_button_pressed(MouseButton::Left);
        if pause || !get_keys_pressed().is_empty() || deal_motion.active() || victory_busy {
            clicks = table_input::Clicks::default();
        }
        // Render the live table behind a modal without dispatching board input.
        macro_rules! draw_board {
            () => {{
                render_generic(&table, keys, deal_ui.confirm, look, DealMotion::default());
            }};
        }
        // The scratch board has deliberately different hitboxes. Any pointer
        // gesture begun on it may dismiss the animation but never play a card.
        // Keyboard commands can continue immediately against the settled board.
        {
            let active = &mut table;
            if active.supermove_frame().is_some() {
                let hold = is_mouse_button_down(MouseButton::Left);
                let release = is_mouse_button_released(MouseButton::Left);
                let pointer = raw_press
                    || hold
                    || release
                    || is_mouse_button_pressed(MouseButton::Right)
                    || is_mouse_button_pressed(MouseButton::Middle)
                    || mouse_wheel().1 != 0.;
                let skip = pointer
                    || pause
                    || reduced_motion
                    || !motion_speed::animated()
                    || !get_keys_pressed().is_empty();
                active.advance_supermove(get_frame_time(), skip);
                if pointer || active.supermove_frame().is_some() {
                    let _ = deal_pointer.filter_left(true, raw_press, hold, release);
                    generic_down = None;
                    held::take();
                    clicks = table_input::Clicks::default();
                    draw_board!();
                    present().await;
                    continue;
                }
            }
        }

        if let Some(Dialog::Peek(active)) = &mut dialog {
            if !window.focused || active.dismiss() {
                dialog = None;
                draw_board!();
            } else if !active.draw(look.face, || draw_board!()) {
                dialog = None;
            }
            present().await;
            continue;
        }
        // The player's own Pause (#493): nothing but Resume is dispatched, so the
        // resuming press can never also move a card.
        if let Some(Dialog::Paused(frosted)) = &mut dialog {
            let resume = pause::resume_requested(raw_press);
            generic_down = None;
            held::take();
            draw_board!();
            if resume {
                dialog = None;
                chrome::message("Resumed.");
            } else {
                frosted.draw(look, generic_layout(&table).card_width);
                pause::draw();
                chrome::message("Paused. Press P, Enter or Space to resume.");
            }
            present().await;
            continue;
        }
        // The card overview (#497) shows the board with the chosen card outlined;
        // like Pause it is modal, so no gesture can fire while it is open.
        if matches!(dialog, Some(Dialog::Overview)) {
            let close = overview.input(raw_press);
            if close {
                overview.close();
                dialog = None;
            } else {
                overview.locate();
            }
            generic_down = None;
            held::take();
            draw_board!();
            if !close {
                overview.draw(&table.game);
            }
            present().await;
            continue;
        }
        // The context menu, the pile list, the notes and the daily patience are
        // modal: their clicks, keys and typing never reach a card.
        if let Some(Dialog::Play(open)) = &mut dialog {
            match open.input(mouse, raw_press) {
                play_overlay::Outcome::Open => {}
                play_overlay::Outcome::Close => dialog = None,
                play_overlay::Outcome::Restart => {
                    dialog = None;
                    restart = true;
                }
                play_overlay::Outcome::Play(day) => {
                    let (variant, seed) = daily::challenge(day);
                    dialog = None;
                    match open_chosen_deal(
                        &mut table,
                        (variant, seed, None),
                        false,
                        &mut asked_deal,
                        &history,
                        unrecorded_win,
                        &|id| Store::for_game(id),
                    ) {
                        Ok(switched) => {
                            daily::note_attempt(day);
                            if let Some(switched) = switched {
                                deal_ui.finish_switch(
                                    switched,
                                    &mut table,
                                    &mut deal_motion,
                                    &mut session_auto,
                                    reduced_motion,
                                    get_time(),
                                );
                            }
                        }
                        Err(message) => checkpoint_status = Some(message),
                    }
                }
                play_overlay::Outcome::Series(play) => {
                    let sure =
                        !loses_a_deal(&table, play, &|id| Store::for_game(id)) || open.confirm();
                    if sure {
                        dialog = None;
                        match open_series_deal(&mut table, play, &history, unrecorded_win, &|id| {
                            Store::for_game(id)
                        }) {
                            Ok(None) => {}
                            Ok(Some(switched)) => {
                                deal_ui.finish_switch(
                                    switched,
                                    &mut table,
                                    &mut deal_motion,
                                    &mut session_auto,
                                    reduced_motion,
                                    get_time(),
                                );
                            }
                            Err(error) => {
                                eprintln!("Series: {error}");
                                checkpoint_status =
                                    Some("Could not save this deal, so it was kept.".into());
                            }
                        }
                    }
                }
            }
            generic_down = None;
            held::take();
            draw_board!();
            if let Some(Dialog::Play(open)) = &mut dialog {
                open.draw();
            }
            present().await;
            continue;
        }
        // A click that skips a cascade cannot also activate New game. Without a
        // win it is a preview.
        if win_dialog::pending() || victory_busy {
            let skip = raw_press || get_last_key_pressed().is_some();
            win_dialog::set_celebrating(victory_busy);
            if victory_busy {
                deal_ui
                    .cascade
                    .advance(get_frame_time(), skip || reduced_motion);
            } else {
                win_dialog::input(raw_press);
            }
            draw_board!();
            for (card, r, angle) in deal_ui.cascade.cards(viewport::projected()) {
                art::turned(r, angle, || face_themed(r, card, look.face));
            }
            if !win_dialog::pending() {
                chrome::message(view_options::current().win.label());
            }
            present().await;
            continue;
        }
        let raw_hold = is_mouse_button_down(MouseButton::Left);
        let raw_release = is_mouse_button_released(MouseButton::Left);
        let (left_pressed, left_down, left_released) =
            deal_pointer.filter_left(deal_motion.active(), raw_press, raw_hold, raw_release);
        // The menu bar sits above the game: it consumes its own clicks, and a chosen
        // item acts as a click on the matching toolbar button.
        let menu = chrome::menu_input(
            mouse,
            raw_press,
            dialog.is_none() && (!pause || deal_ui.confirm.is_some()) && !victory_busy,
        );
        let may_interrupt = !pause && !victory_busy && !deal_motion.active() && stuck.is_none();
        // The hidden cards, while S is held (#898). The deal is marked first, so
        // that closing the window cannot undo it. Hints and Auto never see them.
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let wants_open = is_key_down(KeyCode::S)
            && !ctrl
            && may_interrupt
            && !menu.consumed
            && !menu.pauses_auto
            && !raw_hold
            && !raw_release;
        if !wants_open {
            open_cards = None;
        } else if open_cards.is_some() || is_key_pressed(KeyCode::S) {
            let record = table.progress();
            let message = if !view_options::current().reveal {
                "Turn on Show hidden cards in the Options menu first."
            } else if !table.game.has_hidden_cards() {
                "There are no hidden cards on the table."
            } else {
                let marked = |id| open_cards.as_ref().is_some_and(|(open, _)| *open == id);
                if !marked(record.attempt) {
                    let store = history.as_ref().map_err(ToString::to_string);
                    let noted = store
                        .and_then(|store| store.record_helped(record).map_err(|e| e.to_string()));
                    open_cards = match noted {
                        Ok(_) => {
                            ledger.forget_total();
                            Some((record.attempt, table.game.with_open_cards()))
                        }
                        Err(error) => {
                            eprintln!("Could not mark the deal as helped: {error}");
                            None
                        }
                    };
                }
                if open_cards.is_some() {
                    "Hidden cards shown. This deal does not count in statistics."
                } else {
                    "Could not mark this deal as helped, so its cards stay hidden."
                }
            };
            generic_down = None;
            held::take();
            clicks = table_input::Clicks::default();
            if let Some((_, open)) = &mut open_cards {
                std::mem::swap(&mut table.game, open);
            }
            draw_board!();
            if let Some((_, open)) = &mut open_cards {
                std::mem::swap(&mut table.game, open);
            }
            if open_cards.is_some() {
                chrome::message(message);
            } else {
                checkpoint_status = Some(message.into());
            }
            present().await;
            continue;
        }
        // Inspect an overlapping face before dispatching the play-area
        // menu. A miss still belongs to the menu, never to quick move.
        if may_interrupt
            && !menu.pauses_auto
            && !menu.consumed
            && menu.tool.is_none()
            && !raw_press
            && !raw_hold
            && !raw_release
            && generic_down.is_none()
            && held::current().is_none()
            && !card_flight::with(|f| f.active())
        {
            if let Some(mut request) = card_peek::Peek::request(mouse) {
                clicks = table_input::Clicks::default();
                if request.draw(look.face, || draw_board!()) {
                    dialog = Some(Dialog::Peek(request));
                    present().await;
                    continue;
                }
                if matches!(request, card_peek::Peek::Keyboard(_)) {
                    present().await;
                    continue;
                }
            }
        }
        let idle = !pause && !victory_busy && !deal_motion.active();
        let identity_click =
            raw_press && idle && !menu.consumed && !menu.pauses_auto && chrome::identity_hit(mouse);
        let keys_allowed = may_interrupt && !menu.pauses_auto;
        let choice = menu
            .tool
            .or_else(|| keys_allowed.then(menu_frame::key_choice).flatten())
            // The game and deal at the bottom left is a button for the whole position.
            .or(identity_click.then_some(chrome::Tool::CopyState));
        let outcome = menu_frame::MenuFrame {
            table: &mut table,
            dialog: &mut dialog,
            overview: &overview,
            bookmark: &mut bookmark,
            deal_ui: &mut deal_ui,
            deal_motion: &mut deal_motion,
            foundation_motion: &mut foundation_motion,
            generic_down: &mut generic_down,
            audio: &mut audio,
            status: &mut checkpoint_status,
            history: &history,
            unrecorded_win,
            session_auto,
            reduced_motion,
            look,
            idle,
            mouse,
            client,
        }
        .choose(choice, keys_allowed && context_menu::open_requested());
        match outcome {
            menu_frame::Outcome::Pass => {}
            menu_frame::Outcome::Exit => break,
            menu_frame::Outcome::Done => {
                draw_board!();
                if let Some(status) = &checkpoint_status {
                    checkpoint_message(status);
                }
                present().await;
                continue;
            }
        }
        if menu.pauses_auto {
            // Menus consume the entire frame, including dismissal; their Auto
            // command is explicit, but may not move a card on that frame.
            {
                let active = &mut table;
                if menu.tool == Some(chrome::Tool::Auto)
                    && !pause
                    && !deal_motion.active()
                    && !victory_busy
                {
                    active.toggle_autoplay();
                    session_auto = active.autoplay_enabled();
                }
                active.advance_autoplay(timing.now, true);
            }
            generic_down = None;
            held::take();
            draw_board!();
            present().await;
            continue;
        }
        let win_choice = win_dialog::take_choice();
        let (left_pressed, modal_pressed) = routed_left_presses(
            left_pressed,
            menu.consumed,
            view_options::current().toolbar,
            mouse.y,
        );
        // A won deal needs no second press: pre-arm the confirmation, then click once.
        let win_tool = match win_choice {
            Some(win_dialog::Choice::New) => {
                deal_ui.confirm = Some(Action::New);
                Some(chrome::Tool::New)
            }
            Some(win_dialog::Choice::Replay) => {
                deal_ui.confirm = Some(Action::Restart);
                Some(chrome::Tool::Replay)
            }
            Some(win_dialog::Choice::Statistics) => Some(chrome::Tool::History),
            Some(win_dialog::Choice::Series) => {
                chrome::invoke(chrome::Tool::Series);
                None
            }
            _ => None,
        };
        let exit = if left_pressed
            && look.show_stuck
            && (stuck.is_some() || lost_warning::showing())
            && !pause
            // A message covers the buttons.
            && checkpoint_status.is_none()
            && !deal_motion.active()
        {
            chrome::stuck_tool(mouse)
        } else {
            None
        };
        let (mouse, left_pressed) = match menu.tool.or(exit).or(win_tool) {
            Some(chrome::Tool::SelectDeal | chrome::Tool::CopyDeal) => (mouse, false),
            Some(chrome::Tool::PileHelp) => {
                if dialog.is_none()
                    && pending_checkpoint.is_none()
                    && deal_ui.confirm.is_none()
                    && !switching
                    && !deal_motion.active()
                    && !victory_busy
                {
                    pile_help::toggle();
                }
                (mouse, false)
            }
            Some(chrome::Tool::PastDeals) => (HISTORY_RECT.center(), true),
            Some(tool) => (tool.rect().center(), true),
            None => (mouse, left_pressed),
        };
        let prev_held = held::take();
        let keys_pressed = get_keys_pressed();
        pile_help::observe_input(
            vec2(mx, my),
            [
                KeyCode::Tab,
                KeyCode::Left,
                KeyCode::Right,
                KeyCode::Up,
                KeyCode::Down,
                KeyCode::Enter,
                KeyCode::Space,
            ]
            .iter()
            .any(|key| keys_pressed.contains(key)),
        );

        let right_pressed = is_mouse_button_pressed(MouseButton::Right);
        let right_input = right_pressed || is_mouse_button_released(MouseButton::Right);
        let middle_or_wheel = is_mouse_button_pressed(MouseButton::Middle)
            || is_mouse_button_released(MouseButton::Middle)
            || mouse_wheel() != (0., 0.);
        let other_pointer_input = right_input || middle_or_wheel;
        let interrupted = !keys_pressed.is_empty() || raw_press || other_pointer_input;
        // Keep the pre-interruption motion state and the menu's consumed-close gate.
        // Another input in this frame must not act on the same board.
        let overlay = menu.pauses_auto
            || dialog.is_some()
            || pending_checkpoint.is_some()
            || deal_ui.confirm.is_some()
            || switching
            || victory_busy;
        clicks.update(
            get_time(),
            mouse,
            raw_press,
            overlay
                || menu.consumed
                || other_pointer_input
                || prev_held.is_some()
                || !keys_pressed.is_empty()
                || deal_motion.active(),
        );
        let right_allowed = right_click_allowed(
            right_pressed
                && !is_key_down(KeyCode::LeftControl)
                && !is_key_down(KeyCode::RightControl),
            overlay,
            raw_press
                || raw_hold
                || raw_release
                || middle_or_wheel
                || prev_held.is_some()
                || generic_down.is_some()
                || !keys_pressed.is_empty(),
            deal_motion.active(),
        );

        // Preserve the pre-interruption motion state and physical input even
        // when an overlay or another shortcut consumes it before the board.
        let generic_auto_motion = deal_motion.active() || victory_busy;
        if generic_auto_motion || interrupted || raw_hold || raw_release {
            table.advance_autoplay(timing.now, true);
        }
        deal_motion.advance(timing.delta, interrupted);
        let control = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let open_picker = menu.tool == Some(chrome::Tool::SelectDeal)
            || control && is_key_pressed(chrome::Tool::SelectDeal.code());
        let copy = menu.tool == Some(chrome::Tool::CopyDeal)
            || control && is_key_pressed(chrome::Tool::CopyDeal.code());
        let deal_input = !pause && !victory_busy && (open_picker || copy);
        let help_frame = HelpFrame::new(client);
        let panel = dialog.as_ref().and_then(Dialog::panel);
        let help_key = shortcut(
            is_key_pressed(chrome::Tool::Help.code()),
            left_pressed && panel.is_none(),
            mouse,
            HELP_RECT,
        ) || (panel == Some(Panel::Help)
            && help_frame.clicked_close(cursor, modal_pressed, false));
        let appearance_key = shortcut(
            is_key_pressed(chrome::Tool::Look.code()),
            left_pressed && panel.is_none(),
            mouse,
            appearance_panel::BUTTON,
        );
        let escape = is_key_pressed(KeyCode::Escape);
        let help_can_open = !deal_input
            && (dialog.is_none() || panel.is_some())
            && pending_checkpoint.is_none()
            && deal_ui.confirm.is_none()
            && !switching
            && !victory_busy;
        let question =
            question && window.focused && !menu.consumed && menu.tool.is_none() && !raw_hold;
        if let Some(Dialog::Options(open)) = &mut dialog {
            match open.input(&mut look, modal_pressed) {
                options_dialog::Outcome::Open => {}
                options_dialog::Outcome::Accept => {
                    if let Some(failure) = open.keep(&mut look, &mut table) {
                        checkpoint_status = Some(failure.into());
                    }
                    if open.original.auto_move != look.auto_move {
                        session_auto = look.auto_move;
                        table.stop_finish();
                        table.inherit_autoplay(session_auto, true);
                    }
                    dialog = None;
                }
                options_dialog::Outcome::Cancel => {
                    look = open.discard();
                    dialog = None;
                }
            }
        } else {
            let (next, tab) = help_panel_route(
                panel,
                help_key,
                appearance_key,
                escape,
                help_can_open,
                question,
            );
            match (&mut dialog, next) {
                (Some(Dialog::Help(help)), Some(_)) => {
                    if let Some(tab) = tab {
                        help.show(tab);
                    } else {
                        let mode = table.scoring_mode();
                        help.input(active_variant, mode, help_frame, cursor, modal_pressed);
                    }
                }
                (Some(Dialog::Help(_)), None) => dialog = None,
                (_, Some(Panel::Help)) => {
                    let mut help = HelpOverlay::open(active_variant);
                    if let Some(tab) = tab {
                        help.show(tab);
                    }
                    dialog = Some(Dialog::Help(help));
                }
                (_, Some(Panel::Appearance)) => {
                    dialog = Some(Dialog::Options(Box::new(Options::open(look))));
                }
                (_, None) => {}
            }
        }
        let shown = dialog.as_ref().and_then(Dialog::panel);
        if panel.is_some() || shown.is_some() {
            let board = match &dialog {
                Some(Dialog::Options(open)) => open.board_look(look),
                _ => look,
            };
            board.publish();
            generic_down = None;
            deal_ui.next_auto = get_time() + 0.22;
            render_generic(&table, keys, deal_ui.confirm, board, DealMotion::default());
            look.table.publish();
            match &dialog {
                Some(Dialog::Help(help)) => {
                    help.draw(active_variant, table.scoring_mode(), cursor, help_frame);
                }
                Some(Dialog::Options(open)) => {
                    open.draw(look, cli_reduced_motion || look.reduced_motion);
                }
                _ => {}
            }
            present().await;
            continue;
        }
        let (checkpoint_key, checkpoint_cancelled) = checkpoint_input(
            pending_checkpoint,
            is_key_pressed(chrome::Tool::Save.code()),
            is_key_pressed(chrome::Tool::Resume.code()),
            is_key_pressed(KeyCode::Escape),
            left_pressed,
            mouse,
            checkpoint_frame().cursor(),
        );
        if !deal_input
            && dialog.is_none()
            && !switching
            && (pending_checkpoint.is_some()
                || (checkpoint_key.is_some() && deal_ui.confirm.is_none() && !victory_busy))
        {
            generic_down = None;
            if checkpoint_cancelled {
                if let Some(request) = dialogs.pending() {
                    dialogs.respond(request, host::DialogResult::Cancel);
                }
                checkpoint_status = None;
            } else if let Some(request) = checkpoint_key {
                if !accept_checkpoint(&mut dialogs, request) {
                    checkpoint_status = None;
                } else {
                    let result: Result<(), String> = (|| {
                        let store = checkpoint_store.as_ref().map_err(ToString::to_string)?;
                        match request {
                            CheckpointCommand::Save => {
                                let save = current_save(&table)?;
                                store.save_generic(&save).map_err(|e| e.to_string())?;
                            }
                            CheckpointCommand::Resume => {
                                let saved =
                                    PreparedCheckpoint::load(store, &history, unrecorded_win)?;
                                if saved.forgets_turns(&table) {
                                    return Err(FORGETS_TURNS.into());
                                }
                                saved.install(&mut table);
                                table.inherit_autoplay(session_auto, false);
                                deal_ui.cascade = victory::PileCascade::default();
                                deal_motion = DealMotion::default();
                                deal_ui.history_save_failed = false;
                            }
                        }
                        Ok(())
                    })();
                    checkpoint_status = Some(match result {
                        Ok(()) if request == CheckpointCommand::Save => "Deal saved locally.",
                        Ok(()) => "Saved deal resumed.",
                        Err(error) => {
                            eprintln!("Checkpoint: {error}");
                            match request {
                                CheckpointCommand::Resume if error == solgame_app::resume::TOO_OLD => {
                                    "That save is from an older Solgame and can't be opened."
                                }
                                CheckpointCommand::Resume if error == FORGETS_TURNS => FORGETS_TURNS,
                                CheckpointCommand::Save => "Could not confirm the save. This deal is unchanged.",
                                CheckpointCommand::Resume => "Could not resume a saved unfinished deal. This deal is unchanged.",
                            }
                        }
                    }.to_owned());
                }
            }
            render_generic(&table, keys, deal_ui.confirm, look, DealMotion::default());
            if let Some(request) = dialogs.pending() {
                checkpoint_dialog(request.command);
            } else if let Some(status) = &checkpoint_status {
                checkpoint_message(status);
            }
            deal_ui.next_auto = get_time() + 0.22;
            present().await;
            continue;
        }
        if get_last_key_pressed().is_some() || left_pressed {
            checkpoint_status = None;
        }
        let own_game = menu.tool == Some(chrome::Tool::OwnGame)
            || (may_interrupt
                && !menu.pauses_auto
                && practice::shortcut(chrome::Tool::OwnGame.code()));
        let catalog_key = own_game
            || shortcut(
                is_key_pressed(chrome::Tool::Games.code())
                    || (!klondike_family(&table.game)
                        && is_key_pressed(chrome::Tool::Change.code())),
                left_pressed,
                mouse,
                catalog::BUTTON,
            );
        if let Some(Dialog::Library(picker)) = &mut dialog {
            let frame = catalog::Frame::new(vec2(screen_width(), screen_height()));
            let cursor = vec2(mx, my);
            match picker.input(frame, cursor, modal_pressed, &history) {
                CatalogAction::Close => {
                    dialog = None;
                    deal_ui.next_auto = get_time() + 0.22;
                }
                CatalogAction::KeepOpen => {}
                CatalogAction::Replace(variant) => {
                    let result = if view_options::current().autosave {
                        switch_game_with_autosave(
                            &mut table,
                            variant,
                            &history,
                            unrecorded_win,
                            &|id| Store::for_game(id),
                            picker.resume,
                        )
                    } else {
                        replace_catalog_deal(&mut table, variant);
                        Ok(SwitchOutcome::default())
                    };
                    let switched = match result {
                        Ok(switched) => switched,
                        Err(e) => {
                            eprintln!("Catalog switch failed: {e}");
                            picker.slot_error = true;
                            picker.draw(frame, cursor);
                            present().await;
                            continue;
                        }
                    };
                    deal_ui.finish_switch(
                        switched,
                        &mut table,
                        &mut deal_motion,
                        &mut session_auto,
                        reduced_motion,
                        get_time(),
                    );
                    dialog = None;
                }
            }
            render_generic(&table, keys, deal_ui.confirm, look, deal_motion);
            if let Some(Dialog::Library(picker)) = &mut dialog {
                picker.draw(frame, cursor);
            }
            present().await;
            continue;
        }
        if !deal_input
            && catalog_key
            && dialog.is_none()
            && pending_checkpoint.is_none()
            && deal_ui.confirm.is_none()
            && !switching
            && !is_key_pressed(KeyCode::Escape)
        {
            let mode = active_variant;
            generic_down = None;
            render_generic(&table, keys, deal_ui.confirm, look, DealMotion::default());
            crate::toolkit::keys::discard_typed();
            let mut picker = Catalog::new(match mode {
                SpecGame::DRAW_ONE | SpecGame::DRAW_THREE => SpecGame::klondike(look.draw),
                other => other,
            });
            picker.load_slots(table.next_scoring());
            picker.ask_first = asks_before_leaving(&table.game);
            if matches!(deal_ui.open_attempt, Some((_, Some(_)))) {
                picker.mark_live(active_variant);
            }
            picker.recall(&history);
            if own_game {
                picker.make_own_game();
            }
            picker.draw(
                catalog::Frame::new(vec2(screen_width(), screen_height())),
                vec2(mx, my),
            );
            dialog = Some(Dialog::Library(Box::new(picker)));
            present().await;
            continue;
        }
        let history_key = shortcut(
            is_key_pressed(chrome::Tool::History.code()),
            left_pressed,
            mouse,
            HISTORY_RECT,
        );
        // Of the dialogs, only the deal picker and the past deals come this far.
        if deal_input
            || dialog.is_some()
            || (history_key
                && !is_key_pressed(KeyCode::Escape)
                && deal_ui.confirm.is_none()
                && (!victory_busy || is_key_pressed(chrome::Tool::History.code())))
        {
            generic_down = None;
            let mut switched = None;
            match &mut dialog {
                Some(Dialog::Deal(picker)) => {
                    table.stop_finish();
                    match picker.input(left_pressed, asks_before_leaving(&table.game)) {
                        deal_picker::Outcome::Cancel => dialog = None,
                        deal_picker::Outcome::Waiting => {}
                        deal_picker::Outcome::Start(seed) => {
                            launch_deal(&mut table, active_variant, seed);
                            switched = Some(SwitchOutcome::default());
                        }
                    }
                }
                Some(Dialog::PastDeals(open)) => {
                    match open.input(left_pressed, asks_before_leaving(&table.game), &history) {
                        past_deals::Outcome::Open => {}
                        past_deals::Outcome::Close => {
                            dialog = None;
                            deal_ui.next_auto = get_time() + 0.22;
                        }
                        past_deals::Outcome::Replay(deal) => {
                            dialog = None;
                            match open_chosen_deal(
                                &mut table,
                                deal,
                                true,
                                &mut asked_deal,
                                &history,
                                unrecorded_win,
                                &|id| Store::for_game(id),
                            ) {
                                Ok(opened) => switched = opened,
                                Err(message) => checkpoint_status = Some(message),
                            }
                        }
                    }
                }
                _ if open_picker => {
                    table.stop_finish();
                    crate::toolkit::keys::discard_typed();
                    checkpoint_status = None;
                    let picker = deal_picker::Picker::new(table.game.seed());
                    dialog = Some(Dialog::Deal(picker));
                }
                _ if copy => {
                    table.stop_finish();
                    let (seed, mode) = (table.game.seed(), table.scoring_mode());
                    let identity = deal_picker::current_identity(active_variant, seed, mode);
                    checkpoint_status = Some(clipboard::Copied::Deal.copy(&identity));
                }
                _ => {
                    let summary = menu.tool != Some(chrome::Tool::PastDeals);
                    let open = PastDeals::open(active_variant, summary, &history);
                    dialog = Some(Dialog::PastDeals(Box::new(open)));
                }
            }
            if let Some(switched) = switched {
                deal_ui.finish_switch(
                    switched,
                    &mut table,
                    &mut deal_motion,
                    &mut session_auto,
                    reduced_motion,
                    get_time(),
                );
                dialog = None;
            }
            render_generic(&table, keys, deal_ui.confirm, look, deal_motion);
            match &dialog {
                Some(Dialog::Deal(picker)) => {
                    let mode = table.next_scoring();
                    picker.draw(deal_picker::next_title(active_variant, mode));
                }
                Some(Dialog::PastDeals(open)) => open.draw(),
                _ => {
                    if let Some(message) = checkpoint_status.as_ref().filter(|_| deal_input) {
                        checkpoint_message(message);
                    }
                }
            }
            present().await;
            continue;
        }
        let request_hint = !pause
            && !victory_busy
            && !deal_motion.active()
            && (is_key_pressed(chrome::Tool::Hint.code())
                || left_pressed && chrome::Tool::Hint.rect().contains(mouse));
        if request_hint {
            table.stop_finish();
        }
        let left_pressed = left_pressed && !request_hint && !clicks.repeats_move(get_time(), mouse);
        let mode_key = is_key_pressed(chrome::Tool::Change.code())
            || (left_pressed && MODE_RECT.contains(mouse));
        if klondike_family(&table.game) && !is_key_pressed(KeyCode::Escape) && mode_key {
            deal_ui.confirm = None;
            generic_down = None;
            let freecell = SpecGame::from_id(solgame_core::engine::freecell::FREECELL);
            replaces_freecell = freecell.is_some_and(|game| {
                autosave::has_save(game, table.next_scoring()) && view_options::current().autosave
            });
            let ask = asks_before_leaving(&table.game) || look.confirm_abandon && replaces_freecell;
            if switching || !ask {
                let scoring = table.next_scoring();
                table = GenericTable::new(
                    solgame_core::engine::freecell::FREECELL,
                    deal_picker::random_deal(Some(table.game.seed())),
                )
                .expect("FreeCell is a registered game");
                table.set_next_scoring(scoring);
                table.inherit_autoplay(session_auto, true);
                deal_ui.cascade = victory::PileCascade::default();
                deal_ui.history_save_failed = false;
                switching = false;
                deal_ui.next_auto = get_time() + 0.22;
                deal_motion.begin(reduced_motion);
                card_flight::with(|f| f.reset());
                present().await;
                continue;
            }
            switching = true;
        }
        if switching {
            if is_key_pressed(KeyCode::Escape) {
                switching = false;
            }
            render_generic(&table, keys, deal_ui.confirm, look, DealMotion::default());
            if switching {
                chrome::message(if replaces_freecell {
                    "This replaces your saved FreeCell deal. Press F9 again or Esc to cancel."
                } else {
                    "Start a new FreeCell deal? Press F9 again or Esc to cancel."
                });
            }
            present().await;
            continue;
        }
        let input = board_frame::BoardInput {
            pause,
            generic_auto_motion,
            other_pointer_input,
            raw_release,
            raw_press,
            raw_hold,
            left_pressed,
            left_down,
            left_released,
            interrupted,
            right_allowed,
            right_down: is_mouse_button_down(MouseButton::Right),
            right_released: is_mouse_button_released(MouseButton::Right),
            request_hint,
            reduced_motion,
            menu_pauses_auto: menu.pauses_auto,
            mouse,
            key_count: keys_pressed.len(),
        };
        let mut board = board_frame::BoardFrame {
            active: &mut table,
            look: &mut look,
            keys: &mut keys,
            confirm: &mut deal_ui.confirm,
            generic_down: &mut generic_down,
            clicks: &mut clicks,
            deal_motion: &mut deal_motion,
            foundation_motion: &mut foundation_motion,
            next_auto: &mut deal_ui.next_auto,
            session_auto: &mut session_auto,
            cascade: &mut deal_ui.cascade,
            history_save_failed: &mut deal_ui.history_save_failed,
            unrecorded_win: &mut unrecorded_win,
        };
        let before = board.dispatch(&input, prev_held);
        board.tick(&input, &before, &history);
        board.draw(&input, &before, checkpoint_status.as_deref(), &mut hints);
        present().await;
    }
    keep_for_next_start(&table);
    if restart {
        solgame_app::platform::restart();
    }
}
