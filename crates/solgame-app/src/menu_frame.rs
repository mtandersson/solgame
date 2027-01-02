//! What a choice in the menus does. A choice that also has a button on the
//! toolbar is left to the rest of the frame, which takes it as a click there.
use super::{
    auto_policy, backup_dialog, card_flight, card_overview, chrome, clipboard, context_menu,
    current_save, daily, demo, generic_layout, held, motion_speed, new_table, notes, pause, piles,
    practice, series_dialog, sound, spacing_setting, state_report, victory, view_options,
    Appearance, AttemptId, DealMotion, DealSwitchUi, Dialog, FoundationMotion, GenericOutcome,
    GenericSpot, GenericTable, History, PlayOverlay, PreparedCheckpoint, SpecGame,
};
use chrome::Tool;
use macroquad::prelude::Vec2;
use solgame_core::engine::{save::SaveGame, Game as _};

/// A marked position of the deal on the board (#492): the attempt it belongs to
/// and its save. Returning swaps it with where the player was.
pub(super) type Bookmark = Option<(AttemptId, SaveGame)>;

pub(super) enum Outcome {
    /// Nothing for the menus: the frame goes on.
    Pass,
    /// The choice used up this frame.
    Done,
    Exit,
}

pub(super) struct MenuFrame<'a> {
    pub(super) table: &'a mut GenericTable,
    pub(super) dialog: &'a mut Option<Dialog>,
    pub(super) overview: &'a card_overview::Overview,
    pub(super) bookmark: &'a mut Bookmark,
    pub(super) deal_ui: &'a mut DealSwitchUi,
    pub(super) deal_motion: &'a mut DealMotion,
    pub(super) foundation_motion: &'a mut FoundationMotion,
    pub(super) generic_down: &'a mut Option<(GenericSpot, Vec2)>,
    pub(super) audio: &'a mut sound::Player,
    /// The line below the board, until the next key or click.
    pub(super) status: &'a mut Option<String>,
    pub(super) history: &'a std::io::Result<History>,
    pub(super) unrecorded_win: bool,
    pub(super) session_auto: bool,
    pub(super) reduced_motion: bool,
    pub(super) look: Appearance,
    /// Neither a dialog, a question, a deal nor a win animation is going on.
    pub(super) idle: bool,
    pub(super) mouse: Vec2,
    pub(super) client: Vec2,
}

/// The choice whose key was pressed on its own.
pub(super) fn key_choice() -> Option<Tool> {
    [Tool::Practice, Tool::Demo]
        .into_iter()
        .find(|tool| practice::shortcut(tool.code()))
        .or_else(|| card_overview::Overview::key_pressed().then_some(Tool::Overview))
        .or_else(|| pause::key_pressed().then_some(Tool::Pause))
}

/// Change the setting behind `tool`, if it is one that takes effect at once.
pub(super) fn change_setting(
    tool: Tool,
    audio: &mut sound::Player,
    say: impl FnOnce(&'static str),
) -> bool {
    match tool {
        Tool::Speed => say(motion_speed::label(motion_speed::cycle())),
        Tool::Spacing => say(spacing_setting::cycle().label()),
        Tool::AutoStart => say(auto_policy::cycle().label()),
        Tool::Sound | Tool::Volume => audio.change(tool == Tool::Volume),
        Tool::ZoomPerGame => {
            view_options::toggle(tool);
            say(if view_options::current().zoom_per_game {
                "Each game remembers its own zoom."
            } else {
                "All games have the same zoom."
            });
        }
        Tool::Autosave
        | Tool::Toolbar
        | Tool::Status
        | Tool::Fullscreen
        | Tool::Contrast
        | Tool::ZoomIn
        | Tool::ZoomOut
        | Tool::ZoomReset
        | Tool::Reveal => view_options::toggle(tool),
        _ => return false,
    }
    true
}

pub(super) fn daily_dialog(history: &std::io::Result<History>) -> Dialog {
    let wins = history.as_ref().ok().and_then(|h| h.all_wins().ok());
    let wins = wins.unwrap_or_default();
    Dialog::Play(PlayOverlay::Daily(daily::Daily::new(
        daily::today(),
        daily::Record::new(
            daily::load_attempts(),
            wins.iter().map(|w| (w.deal.variant, w.deal.seed)).collect(),
        ),
    )))
}

/// `game` is what a new series starts from.
pub(super) fn series_dialog(table: &GenericTable, game: SpecGame) -> Dialog {
    let record = table.attempt_state().1;
    Dialog::Play(PlayOverlay::Series(Box::new(series_dialog::Dialog::open(
        game,
        table.progress().deal,
        record.filter(|_| table.counts_as_played()),
        table.next_scoring(),
    ))))
}

/// `deal` is the unfinished one on the table.
pub(super) fn backup_dialog(deal: Option<Result<SaveGame, String>>) -> Dialog {
    Dialog::Play(PlayOverlay::Backup(Box::new(backup_dialog::Dialog::open(
        deal,
        view_options::current().autosave,
    ))))
}

impl MenuFrame<'_> {
    pub(super) fn choose(&mut self, tool: Option<Tool>, context_menu: bool) -> Outcome {
        let attempt = self.table.attempt_state().0;
        self.bookmark.take_if(|(id, _)| *id != attempt);
        chrome::set_bookmark(!self.table.game.spec().is_memory(), self.bookmark.is_some());
        if context_menu {
            let menu = context_menu::ContextMenu::open(self.mouse);
            self.open(Dialog::Play(PlayOverlay::Menu(menu)));
            return Outcome::Done;
        }
        let Some(tool) = tool else {
            return Outcome::Pass;
        };
        let mut said = None;
        if change_setting(tool, self.audio, |text| said = Some(text)) {
            if let Some(text) = said {
                self.say(text);
            }
            return Outcome::Done;
        }
        match tool {
            Tool::Exit => return Outcome::Exit,
            Tool::Practice
            | Tool::Demo
            | Tool::Overview
            | Tool::Pause
            | Tool::Piles
            | Tool::Notes
            | Tool::Daily
            | Tool::Series
            | Tool::Backup => match self.dialog_for(tool) {
                Ok(dialog) => self.open(dialog),
                Err(refusal) => self.say(refusal),
            },
            Tool::Mark => {
                let message = self.mark(attempt);
                self.say(message);
            }
            Tool::ReturnToMark => {
                let message = self.return_to_mark().unwrap_or_else(|error| {
                    eprintln!("Return to mark: {error}");
                    "Could not return to the mark. This deal is unchanged."
                });
                self.say(message);
            }
            Tool::CopyState => {
                self.release();
                let copied = clipboard::Copied::GameState.copy(&self.report());
                self.say(&copied);
            }
            Tool::WinStyle => {
                view_options::toggle(tool);
                if self.reduced_motion {
                    self.say("Reduced motion is on, so no win animation is shown.");
                } else {
                    let style = view_options::current().win;
                    self.release();
                    let (game, layout) = (&self.table.game, generic_layout(self.table));
                    self.deal_ui.cascade = victory::PileCascade::preview(game, layout, style);
                }
            }
            _ => return Outcome::Pass,
        }
        Outcome::Done
    }

    /// Answer on the line below the board. The question that stood there is dropped.
    fn say(&mut self, message: &str) {
        self.deal_ui.confirm = None;
        *self.status = Some(message.to_owned());
    }

    /// Give up a drag.
    fn release(&mut self) {
        *self.generic_down = None;
        held::take();
    }

    fn open(&mut self, dialog: Dialog) {
        self.release();
        *self.status = None;
        if matches!(dialog, Dialog::Overview) {
            self.overview.locate();
        }
        *self.dialog = Some(dialog);
    }

    /// Whether the player may be interrupted now.
    fn free(&self) -> bool {
        self.idle && self.table.game.outcome() != GenericOutcome::Stuck
    }

    /// The dialog behind a choice, or why it can't open now.
    fn dialog_for(&self, tool: Tool) -> Result<Dialog, &'static str> {
        let variant = self.table.variant();
        // A stuck deal is a good time to see how the game is played, and it may
        // be given up in a series.
        let ready = match tool {
            Tool::Demo | Tool::Series => self.idle,
            Tool::Practice => self.free() && !card_flight::with(|f| f.active()),
            _ => self.free(),
        };
        if !ready {
            return Err(match tool {
                Tool::Practice => "Can't start practice right now.",
                Tool::Demo => "Can't start the demo right now.",
                Tool::Overview => "Can't open the card overview right now.",
                Tool::Pause => "Can't pause right now.",
                Tool::Piles => "Can't list the piles right now.",
                Tool::Notes => "Can't open notes right now.",
                Tool::Daily => "Can't open the daily patience right now.",
                Tool::Series => "Can't open the series right now.",
                _ => "Can't back up right now.",
            });
        }
        Ok(match tool {
            Tool::Practice => Dialog::Practice(
                practice::Practice::new().ok_or("Can't start practice right now.")?,
            ),
            Tool::Demo => {
                let scoring = self.table.next_scoring();
                let deal = move |seed| new_table(variant, seed, scoring).ok();
                let demo = demo::Demo::new(variant.title().into(), deal);
                Dialog::Demo(demo.ok_or("Can't start the demo right now.")?)
            }
            Tool::Overview => Dialog::Overview,
            Tool::Pause => Dialog::Paused(Default::default()),
            Tool::Piles => {
                let piles = piles::Piles::open(variant.title(), &self.table.game);
                Dialog::Play(PlayOverlay::Piles(piles))
            }
            Tool::Notes => {
                crate::toolkit::keys::discard_typed();
                let seed = self.table.game.seed();
                let notes = notes::Notes::open(variant.id(), variant.title(), seed);
                Dialog::Play(PlayOverlay::Notes(notes))
            }
            Tool::Daily => daily_dialog(self.history),
            Tool::Series => series_dialog(self.table, variant),
            _ => {
                let playing = self.table.game.outcome() == GenericOutcome::Playing
                    && self.table.attempt_state().1.is_some();
                backup_dialog(playing.then(|| current_save(self.table)))
            }
        })
    }

    fn mark(&mut self, attempt: AttemptId) -> &'static str {
        if self.table.game.spec().is_memory() {
            "No marks here: a card you have seen cannot be unseen."
        } else if !self.free() {
            "Can't mark right now."
        } else if let Ok(save) = current_save(self.table) {
            *self.bookmark = Some((attempt, save));
            "Position marked. Return to mark brings you back."
        } else {
            "Can't mark this position."
        }
    }

    fn return_to_mark(&mut self) -> Result<&'static str, String> {
        if !self.free() {
            return Err("Can't return right now.".into());
        }
        // A mark on another deal is gone by now.
        let (attempt, saved) = self.bookmark.clone().ok_or("No mark on this deal")?;
        let here = current_save(self.table)?;
        PreparedCheckpoint::prepare(saved, self.history, self.unrecorded_win)?.install(self.table);
        self.table.stop_finish();
        self.table.inherit_autoplay(self.session_auto, false);
        self.deal_ui.cascade = victory::PileCascade::default();
        *self.deal_motion = DealMotion::default();
        self.foundation_motion.clear();
        self.deal_ui.history_save_failed = false;
        self.release();
        // Where the player was becomes the mark, so returning again undoes the jump.
        *self.bookmark = Some((attempt, here));
        Ok("Returned to the mark. Return again to come back here.")
    }

    /// The whole position as text, for a bug report.
    fn report(&self) -> String {
        let (look, view) = (&self.look, view_options::current());
        let on = |value: bool| if value { "On" } else { "Off" };
        state_report::report(
            &self.table.game,
            current_save(self.table),
            &state_report::Context {
                title: self.table.variant().title(),
                progress: self.table.progress(),
                settings: vec![
                    format!("Auto: {}", on(self.table.autoplay_enabled())),
                    format!("Safe moves after each move: {}", on(look.auto_move)),
                    format!("Auto may turn hidden cards: {}", on(look.forced_reveals)),
                    format!("Input: {:?}", look.input),
                    format!("Reduced motion: {}", on(self.reduced_motion)),
                    motion_speed::label(motion_speed::current()).into(),
                    solgame_app::card_spacing::current().label().into(),
                    format!(
                        "Window: {}x{}, zoom {}%, toolbar {}, status bar {}, high contrast {}",
                        self.client.x,
                        self.client.y,
                        view.zoom,
                        on(view.toolbar),
                        on(view.status),
                        on(view.contrast)
                    ),
                ],
            },
        )
    }
}
