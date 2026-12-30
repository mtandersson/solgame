//! Shared session commands and startup for the terminal and window.
// As in the library, an error must not end a game.
#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]
// The terminal reads the same preferences but only exposes some commands.
#![cfg_attr(not(feature = "window"), allow(dead_code))]
#[cfg(not(any(
    feature = "window",
    all(any(feature = "tui", feature = "web"), not(target_arch = "wasm32"))
)))]
compile_error!("enable window for WebAssembly, or at least one of window, tui and web on desktop");

// Its `println` and `eprintln` do not panic when the terminal is gone.
#[macro_use]
extern crate solgame_app;

#[cfg(feature = "window")]
use solgame_app::generic_board::GenericBoard;
use solgame_app::generic_table::GenericTable;
#[cfg(any(test, feature = "window"))]
use solgame_app::generic_table::Spot as GenericSpot;
use solgame_core::engine::{
    Action as EngineAction, Course, Game as _, Outcome as GenericOutcome, RuleGame,
};
// Resolve the graphical modules next to the shared modules.
#[cfg(feature = "window")]
#[path = "window.rs"]
mod window;
#[cfg(feature = "window")]
use window::*;
mod appearance;
mod auto_policy;
mod autosave;
mod deal_number;
mod frontend;
mod game_names;
#[cfg(not(target_arch = "wasm32"))]
mod launch;
mod motion_speed;
mod rank;
mod recent_games;
mod saved_rules;
mod series;
#[cfg(all(feature = "web", not(target_arch = "wasm32")))]
mod server;
#[cfg(all(feature = "tui", not(target_arch = "wasm32")))]
mod tui;
#[cfg(solgame_sparkle)]
mod updater;
mod view_options;
use appearance::Appearance;
#[cfg(feature = "window")]
use solgame_app::history::RecordedScore;
use solgame_app::history::{AttemptId, History, Win};
use solgame_app::host;
#[cfg(feature = "window")]
use solgame_app::host::{shared_keys, CheckpointCommand, Dialogs};
use solgame_app::resume::Store;
use solgame_app::spec_game::SpecGame;
#[cfg(feature = "window")]
use solgame_core::engine::ZoneId;
#[cfg(any(test, feature = "window"))]
use solgame_core::engine::ZoneRole;
use solgame_core::DrawProfile;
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
/// What the player asked for with the Hint and Super hint commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HintRequest {
    Next,
    /// Every hint at once, or none again.
    All,
}
#[derive(Default)]
struct Hints {
    position: Option<RuleGame>,
    actions: Vec<EngineAction>,
    index: usize,
    /// All of `actions` are shown, not only the one at `index`.
    all: bool,
    /// Asked for by the last command, so a screen reader says it.
    fresh: bool,
}
impl Hints {
    fn clear(&mut self) {
        *self = Self::default();
    }
    fn update(&mut self, request: Option<HintRequest>, game: &RuleGame) {
        if self.position.as_ref().is_some_and(|p| p != game) {
            self.clear();
        }
        let Some(request) = request else {
            return;
        };
        let all = request == HintRequest::All;
        if all && self.all {
            self.clear();
        } else if self.position.is_none() {
            self.position = Some(game.clone());
            self.actions = solgame_core::engine::assist::hints(game);
        } else if !all && !self.all && !self.actions.is_empty() {
            self.index = (self.index + 1) % self.actions.len();
        }
        self.all = all && self.position.is_some();
    }
    /// The hint in words, until the next command.
    fn spoken(&self, game: &RuleGame) -> Option<String> {
        if !self.fresh || self.position.as_ref() != Some(game) {
            return None;
        }
        if self.all && !self.actions.is_empty() {
            return Some(solgame_app::announcer::all_hints_phrase(
                game,
                &self.actions,
            ));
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
        if self.all {
            if matches!(hint, EngineAction::Pair(..) | EngineAction::RemoveGroup(_)) {
                "Super hint: cards with the same number go together. M hides them."
            } else {
                "Super hint: each card has its own number and color. M hides them."
            }
        } else if hint == EngineAction::Fill {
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
        Self::prepare_with_clock(
            save,
            history,
            unrecorded_win,
            std::sync::Arc::new(solgame_app::clock::SystemClock),
        )
    }

    fn prepare_with_clock(
        save: solgame_core::engine::save::SaveGame,
        history: &std::io::Result<History>,
        unrecorded_win: bool,
        clock: std::sync::Arc<dyn solgame_app::clock::Clock>,
    ) -> Result<Self, String> {
        if unrecorded_win {
            return Err("A win could not be recorded this session".into());
        }
        let history = history.as_ref().map_err(ToString::to_string)?;
        GenericTable::from_save_with_clock(save, history, clock)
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

#[cfg(all(test, feature = "window"))]
fn command(active: &mut GenericTable, action: Action, confirm: &mut Option<Action>) -> bool {
    command_with(&deal_number::SystemDealNumbers, active, action, confirm)
}

/// Carry out a board command. A deal is only replaced once its command is
/// confirmed; true when that put a new one on the table.
fn command_with(
    numbers: &dyn deal_number::DealNumberSource,
    active: &mut GenericTable,
    action: Action,
    confirm: &mut Option<Action>,
) -> bool {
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
            *confirm = None;
            if let Err(error) = replace_deal_with(numbers, active, action) {
                eprintln!("{error}");
                return false;
            }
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
fn replace_deal_with(
    numbers: &dyn deal_number::DealNumberSource,
    active: &mut GenericTable,
    action: Action,
) -> Result<(), String> {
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
        deal_number::from_source(numbers, Some(current))
    };
    let auto = active.autoplay_enabled();
    *active = active
        .deal_again(seed, draw, mode)
        .map_err(|error| format!("Could not deal: {error}"))?;
    active.inherit_autoplay(auto, true);
    Ok(())
}

/// What the program was started with. `std::env::args` panics on a name that is
/// not Unicode, also that of the folder the program is in.
fn arguments() -> impl Iterator<Item = String> {
    std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
}

fn start_seed() -> u64 {
    start_seed_from(&deal_number::SystemDealNumbers, arguments())
}

fn start_seed_from(
    numbers: &dyn deal_number::DealNumberSource,
    mut args: impl Iterator<Item = String>,
) -> u64 {
    while let Some(a) = args.next() {
        if a == "--seed" {
            if let Some(seed) = args.next().and_then(|v| v.parse().ok()) {
                return seed;
            }
        }
    }
    deal_number::from_source(numbers, None)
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

#[cfg(feature = "window")]
fn replace_catalog_deal(table: &mut GenericTable, variant: SpecGame) -> Result<(), String> {
    replace_catalog_deal_with(&deal_number::SystemDealNumbers, table, variant)
}

fn replace_catalog_deal_with(
    numbers: &dyn deal_number::DealNumberSource,
    table: &mut GenericTable,
    variant: SpecGame,
) -> Result<(), String> {
    let seed = deal_number::from_source(numbers, Some(table.game.seed()));
    launch_deal(table, variant, seed)
}

/// The active deal in the generic save format, whichever table holds it.
fn current_save(table: &GenericTable) -> Result<solgame_core::engine::save::SaveGame, String> {
    table.save().map_err(|e| e.to_string())
}

/// Result of switching games with automatic per-game saves.
#[derive(Debug, Default, PartialEq, Eq)]
struct SwitchOutcome {
    /// The deal being left was stored in its game's slot (so it is not abandoned).
    saved: bool,
    /// A stored deal of the target game was resumed instead of a fresh one.
    resumed: bool,
}

/// Switch to `variant`. A different game keeps the deal in progress in its own
/// slot and resumes the target game's slot when one exists; choosing the game
/// already on the table starts a fresh deal as before.
#[cfg(feature = "window")]
fn switch_game_with_autosave(
    table: &mut GenericTable,
    variant: SpecGame,
    history: &std::io::Result<History>,
    unrecorded_win: bool,
    slot: &dyn Fn(&str) -> std::io::Result<Store>,
    resume: bool,
) -> Result<SwitchOutcome, String> {
    switch_game_with_autosave_using(
        &deal_number::SystemDealNumbers,
        table,
        variant,
        history,
        unrecorded_win,
        slot,
        resume,
    )
}

fn switch_game_with_autosave_using(
    numbers: &dyn deal_number::DealNumberSource,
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
    }
    let seed = deal_number::from_source(numbers, Some(table.game.seed()));
    let fresh = new_table(variant, seed, table.next_scoring())?;
    if !resume {
        if let Err(e) = autosave::discard(&store, target) {
            eprintln!("Unreadable save preserved: {e}");
        }
    }
    *table = fresh;
    Ok(outcome)
}

fn catalog_for_table(active: &GenericTable) -> SpecGame {
    active.variant()
}

/// The deal on the table stays if the new one cannot be made.
fn launch_deal(table: &mut GenericTable, game: SpecGame, seed: u64) -> Result<(), String> {
    *table = new_table(game, seed, table.next_scoring())?;
    Ok(())
}

fn new_table(
    game: SpecGame,
    seed: u64,
    scoring: solgame_core::scoring::Mode,
) -> Result<GenericTable, String> {
    use solgame_core::engine::klondike::{KLONDIKE_DRAW1, KLONDIKE_DRAW3};
    let id = game.id();
    let classic = |draw| GenericTable::classic(draw, seed, scoring);
    let mut table = match id {
        KLONDIKE_DRAW1 => classic(DrawProfile::One),
        KLONDIKE_DRAW3 => classic(DrawProfile::Three),
        _ => GenericTable::new(id, seed),
    }
    .map_err(|error| format!("Could not deal {}: {error}", game.title()))?;
    table.set_next_scoring(scoring);
    Ok(table)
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

#[cfg(target_arch = "wasm32")]
fn main() {
    window::run();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    #[cfg(solgame_sparkle)]
    if updater::testing() {
        updater::test();
    }
    let result = match launch::mode(arguments(), launch::Build::THIS, launch::graphical) {
        Ok(launch::Mode::Help) => {
            println!("{}", launch::HELP);
            Ok(())
        }
        #[cfg(feature = "window")]
        Ok(launch::Mode::Window) => {
            window::run();
            Ok(())
        }
        #[cfg(feature = "tui")]
        Ok(launch::Mode::Terminal(terminal)) => tui::run(terminal).map_err(|e| e.to_string()),
        #[cfg(feature = "web")]
        Ok(launch::Mode::Web { at, open }) => server::run(at, open).map_err(|e| e.to_string()),
        #[cfg(not(all(feature = "window", feature = "tui", feature = "web")))]
        Ok(_) => Err("This build has no such way to play.".into()),
        Err(error) => Err(error),
    };
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
pub(crate) fn spider_spec(id: &str) -> SpecGame {
    solgame_app::spec_game::SpecGame::from_id(id).unwrap()
}

#[cfg(test)]
pub(crate) fn column_spot(table: &GenericTable, column: usize, index: usize) -> GenericSpot {
    GenericSpot {
        zone: table.game.spec().zones_of(ZoneRole::Tableau)[column],
        index,
    }
}
