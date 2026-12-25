//! The screen before the first game (#1110): the empty table with the menus and
//! the toolbar. What needs a game on the table is greyed out.
use super::*;
use chrome::Tool;
use past_deals::Outcome as PastOutcome;

pub(super) enum Start {
    Fresh,
    /// The deal on the table goes on where it was left.
    Resumed,
    Quit,
    /// Close Solgame and start it again.
    Restart,
}

/// What a frame of an open dialog leads to.
enum Step {
    Stay,
    Close,
    Leave(Start),
}

/// What works without a game.
const OFFERED: &[Tool] = &[
    Tool::Games,
    Tool::Look,
    Tool::History,
    Tool::PastDeals,
    Tool::Daily,
    Tool::Series,
    Tool::OwnGame,
    Tool::Practice,
    Tool::Backup,
    Tool::About,
    Tool::Exit,
    Tool::Toolbar,
    Tool::Status,
    Tool::Fullscreen,
    Tool::Contrast,
    Tool::ZoomIn,
    Tool::ZoomOut,
    Tool::ZoomReset,
    Tool::ZoomPerGame,
    Tool::Sound,
    Tool::Volume,
    Tool::Speed,
    Tool::Spacing,
    Tool::WinStyle,
    Tool::AutoStart,
    Tool::Autosave,
    Tool::Reveal,
];

const CHOOSE: Rect = Rect::new(W * 0.5 - 130., H * 0.5 - 21., 260., 42.);

pub(super) struct StartScreen<'a> {
    pub(super) window: &'a mut WindowInput,
    pub(super) subscriber: usize,
    #[cfg(screen_reader)]
    pub(super) reader: &'a mut screen_reader::Reader,
    pub(super) look: &'a mut Appearance,
    /// Takes the chosen deal. Until then it holds one that nobody has seen.
    pub(super) table: &'a mut GenericTable,
    pub(super) audio: &'a mut sound::Player,
    pub(super) history: &'a std::io::Result<History>,
    pub(super) monitor: &'a window_size::Monitor,
    pub(super) reduced_motion: bool,
    /// On the message line, or at the top of the game library.
    pub(super) notice: Option<String>,
    /// The deal that would replace a saved one, once the player was told.
    pub(super) asked: Option<past_deals::Launch>,
}

impl StartScreen<'_> {
    pub(super) async fn run(mut self) -> Start {
        let offered = offered(Store::for_user().is_ok_and(|store| store.exists()));
        let mut dialog = Some(self.library());
        #[cfg(screen_reader)]
        let mut spoken = None;
        loop {
            macroquad::input::utils::repeat_all_miniquad_input(self.window, self.subscriber);
            self.window.question = false;
            #[cfg(target_arch = "wasm32")]
            {
                view_options::sync_fullscreen();
                use solgame_app::platform::{closing, Closing};
                let text = matches!(&dialog, Some(Dialog::Play(open)) if open.unsaved());
                closing(if text {
                    Closing::Loses
                } else {
                    Closing::LosesNothing
                });
            }
            #[cfg(screen_reader)]
            {
                // A notice is read out until the next key or click.
                if get_last_key_pressed().is_some() || is_mouse_button_pressed(MouseButton::Left) {
                    spoken.clone_from(&self.notice);
                }
                let fresh = self.notice.as_ref().filter(|_| self.notice != spoken);
                self.reader.update(self.window.focused, false, || {
                    use screen_reader::View;
                    if let Some(notice) = fresh {
                        return View::Board(notice.clone());
                    }
                    let title = dialog.as_ref().and_then(Dialog::title);
                    View::Dialog(
                        title
                            .or_else(chrome::open_title)
                            .unwrap_or("Select game (F10)"),
                    )
                });
            }
            art::begin_card_frame();
            if exit_requested() {
                return Start::Quit;
            }
            self.look.publish();
            if let Some(Dialog::Practice(example)) = &mut dialog {
                if example.frame(*self.look, self.window.focused) {
                    dialog = None;
                }
                next_frame().await;
                continue;
            }
            viewport::scroll();
            viewport::limit_for(self.monitor.pixels_per_mm(screen_dpi_scale()));
            let viewport = Viewport::new(vec2(screen_width(), screen_height()), vec2(W, H));
            set_camera(&viewport.camera());
            let mouse = viewport.pointer(Vec2::from(mouse_position()));
            let click = is_mouse_button_pressed(MouseButton::Left);
            let menu = chrome::menu_input(mouse, click, dialog.is_none());
            let step = if let Some(open) = &mut dialog {
                self.input(open, mouse, click)
            } else {
                let direct = (!menu.pauses_auto)
                    .then(|| pressed_tool(&offered, mouse, click))
                    .flatten();
                match menu.tool.or(direct) {
                    Some(tool) => self.choose(tool, &mut dialog),
                    None => Step::Stay,
                }
            };
            match step {
                Step::Stay => {}
                Step::Close => dialog = None,
                Step::Leave(start) => {
                    // The key or click that chose the deal must not act on it.
                    next_frame().await;
                    return start;
                }
            }
            self.draw(&offered, dialog.as_mut(), mouse);
            present().await;
        }
    }

    fn library(&self) -> Dialog {
        crate::toolkit::keys::discard_typed();
        let mut picker = Catalog::opening(self.last_played());
        picker.load_slots(self.look.scoring);
        picker.recall(self.history);
        Dialog::Library(Box::new(picker))
    }

    fn last_played(&self) -> SpecGame {
        recent_games::opening_choice(&recent_games::load(), SpecGame::klondike(self.look.draw))
    }

    fn choose(&mut self, tool: Tool, dialog: &mut Option<Dialog>) -> Step {
        self.notice = None;
        let mut said = None;
        if menu_frame::change_setting(tool, self.audio, |text| said = Some(text.to_owned())) {
            self.notice = said;
            return Step::Stay;
        }
        *dialog = Some(match tool {
            Tool::Exit => return Step::Leave(Start::Quit),
            Tool::Resume => return self.resume(),
            Tool::WinStyle => {
                view_options::toggle(tool);
                self.notice = Some(view_options::current().win.label().into());
                return Step::Stay;
            }
            Tool::Games => self.library(),
            Tool::OwnGame => {
                let mut library = self.library();
                if let Dialog::Library(picker) = &mut library {
                    picker.make_own_game();
                }
                library
            }
            Tool::Look => Dialog::Options(Box::new(Options::open(*self.look))),
            Tool::History | Tool::PastDeals => {
                let summary = tool == Tool::History;
                let open = PastDeals::open(self.last_played(), summary, self.history);
                Dialog::PastDeals(Box::new(open))
            }
            Tool::Practice => Dialog::Practice(practice::Practice::new()),
            Tool::Daily => menu_frame::daily_dialog(self.history),
            Tool::Series => menu_frame::series_dialog(self.table, self.last_played()),
            Tool::Backup => menu_frame::backup_dialog(None),
            _ => return Step::Stay,
        });
        Step::Stay
    }

    fn resume(&mut self) -> Step {
        let loaded = Store::for_user()
            .map_err(|error| error.to_string())
            .and_then(|store| PreparedCheckpoint::load(&store, self.history, false));
        match loaded {
            Ok(saved) => {
                saved.install(self.table);
                Step::Leave(Start::Resumed)
            }
            Err(error) => {
                eprintln!("Checkpoint: {error}");
                self.notice =
                    Some("Could not continue the saved deal. Its file was left untouched.".into());
                Step::Stay
            }
        }
    }

    fn input(&mut self, dialog: &mut Dialog, mouse: Vec2, click: bool) -> Step {
        match dialog {
            Dialog::Library(picker) => self.library_input(picker, click),
            Dialog::Options(open) => match open.input(self.look, click) {
                options_dialog::Outcome::Open => Step::Stay,
                options_dialog::Outcome::Accept => {
                    self.notice = open.keep(self.look, self.table).map(Into::into);
                    Step::Close
                }
                options_dialog::Outcome::Cancel => {
                    *self.look = open.discard();
                    Step::Close
                }
            },
            Dialog::PastDeals(open) => match open.input(click, self.history) {
                PastOutcome::Open => Step::Stay,
                PastOutcome::Close => Step::Close,
                PastOutcome::Replay(deal) => self.deal(deal),
            },
            Dialog::Play(open) => match open.input(mouse, click) {
                play_overlay::Outcome::Open => Step::Stay,
                play_overlay::Outcome::Close => Step::Close,
                play_overlay::Outcome::Restart => Step::Leave(Start::Restart),
                play_overlay::Outcome::Play(day) => {
                    let (game, seed) = daily::challenge(day);
                    let step = self.deal((game, seed, None));
                    if matches!(step, Step::Leave(_)) {
                        daily::note_attempt(day);
                    }
                    step
                }
                play_overlay::Outcome::Series(play) => self.series(open, play),
            },
            _ => Step::Close,
        }
    }

    /// Play a deal from the calendar or the past deals. Another saved deal of
    /// that game is only replaced when the player chooses the deal twice.
    fn deal(&mut self, deal: past_deals::Launch) -> Step {
        let (game, seed, scoring) = deal;
        let play = series_dialog::Play {
            game,
            seed,
            given_up: false,
        };
        let next = self.table.next_scoring();
        self.table.set_next_scoring(scoring.unwrap_or(next));
        let step = if appearance::confirm_abandon()
            && self.asked != Some(deal)
            && loses_a_deal(self.table, play)
        {
            self.asked = Some(deal);
            self.notice = Some(format!(
                "{} has a saved deal. Choose the same deal again to replace it.",
                game.title()
            ));
            Step::Close
        } else {
            self.open(play)
        };
        self.table.set_next_scoring(next);
        step
    }

    fn series(&mut self, open: &mut PlayOverlay, play: series_dialog::Play) -> Step {
        if loses_a_deal(self.table, play) && !open.confirm() {
            return Step::Stay;
        }
        self.open(play)
    }

    fn open(&mut self, play: series_dialog::Play) -> Step {
        match open_series_deal(self.table, play, self.history, false, &|id| {
            Store::for_game(id)
        }) {
            Ok(Some(switched)) if switched.resumed => Step::Leave(Start::Resumed),
            Ok(_) => Step::Leave(Start::Fresh),
            Err(error) => {
                eprintln!("Could not open the deal: {error}");
                self.notice =
                    Some("Could not open that deal. Your saved deals are unchanged.".into());
                Step::Close
            }
        }
    }

    fn library_input(&mut self, picker: &mut Catalog, click: bool) -> Step {
        let frame = catalog::Frame::new(vec2(screen_width(), screen_height()));
        let variant = match picker.input(frame, mouse_position().into(), click, self.history) {
            CatalogAction::Close => return Step::Close,
            CatalogAction::KeepOpen => return Step::Stay,
            CatalogAction::Replace(variant) => variant,
        };
        if view_options::current().autosave {
            let id = autosave::id(variant, self.look.scoring);
            let slot = Store::for_game(id).map_err(|e| e.to_string());
            if picker.resume {
                match slot.and_then(|slot| autosave::take(&slot, id, self.history, false)) {
                    Ok(Some(saved)) => {
                        saved.install(self.table);
                        return Step::Leave(Start::Resumed);
                    }
                    Ok(None) => {}
                    Err(error) => eprintln!("Could not restore {id}: {error}"),
                }
                self.notice =
                    Some("Could not resume the saved deal. Choose New deal to start fresh.".into());
                return Step::Stay;
            }
            if let Err(error) = slot.and_then(|slot| autosave::discard(&slot, id)) {
                eprintln!("Keeping unreadable save for {id}: {error}");
            }
        }
        let seed = self.table.game.seed();
        launch_deal(self.table, variant, seed);
        Step::Leave(Start::Fresh)
    }

    fn draw(&self, offered: &[Tool], dialog: Option<&mut Dialog>, mouse: Vec2) {
        ui::table::board::background(*self.look);
        chrome::header_bar();
        offered.iter().copied().for_each(chrome::note_shown);
        for tool in ui::table::board::TOOLBAR {
            if offered.contains(&tool) {
                chrome::button(tool, None, false, mouse);
            } else {
                chrome::disabled(tool);
            }
        }
        chrome::status_bar();
        chrome::message(self.notice.as_deref().unwrap_or(if Tool::Exit.available() {
            "Select a game to begin. Ctrl+Q quits."
        } else {
            "Select a game to begin."
        }));
        let Some(dialog) = dialog else {
            return shortcut_button(CHOOSE, "Select game (F10)", 21., mouse);
        };
        match dialog {
            Dialog::Library(picker) => picker.draw_with_notice(
                catalog::Frame::new(vec2(screen_width(), screen_height())),
                mouse_position().into(),
                self.notice.as_deref(),
            ),
            Dialog::Options(open) => {
                open.draw(*self.look, self.reduced_motion || self.look.reduced_motion);
            }
            Dialog::PastDeals(open) => open.draw(),
            Dialog::Play(open) => open.draw(),
            _ => {}
        }
    }
}

fn offered(saved_deal: bool) -> Vec<Tool> {
    let saved = saved_deal.then_some(Tool::Resume);
    OFFERED.iter().copied().chain(saved).collect()
}

/// The command whose key or toolbar button was pressed on its own. The menus
/// take the keys with Ctrl themselves.
fn pressed_tool(offered: &[Tool], mouse: Vec2, click: bool) -> Option<Tool> {
    let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    // S is held to see the hidden cards; it does not change the setting.
    let key = |tool: &Tool| {
        !ctrl && !tool.command().2 && *tool != Tool::Reveal && is_key_pressed(tool.code())
    };
    let button = |tool: &Tool| {
        click
            && view_options::current().toolbar
            && ui::table::board::TOOLBAR.contains(tool)
            && tool.rect().contains(mouse)
    };
    let chosen = offered.iter().find(|tool| key(tool) || button(tool));
    chosen
        .copied()
        .or((click && CHOOSE.contains(mouse)).then_some(Tool::Games))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_works_without_a_game_is_offered() {
        let without_save = offered(false);
        for tool in [Tool::History, Tool::PastDeals, Tool::Look, Tool::Games] {
            assert!(without_save.contains(&tool));
        }
        for tool in [
            Tool::New,
            Tool::Replay,
            Tool::Undo,
            Tool::Hint,
            Tool::Save,
            Tool::Resume,
            Tool::Notes,
            Tool::CopyState,
            Tool::SelectDeal,
            Tool::Help,
        ] {
            assert!(!without_save.contains(&tool), "{tool:?} needs a game");
        }
        assert!(offered(true).contains(&Tool::Resume));
    }
}
