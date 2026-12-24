//! The normal board frame, reached only after modal and menu input has had first refusal.
//! Dispatch owns gestures, tick advances the game, and draw presents the settled result.
//! A paint may itself advance visual effects; never run it for a consumed modal frame.
use super::{
    animate_table, button_rect, card_flight, checkpoint_message, chrome, command, cycle_appearance,
    drag_held, draw_flights, draw_foundation_motion, fit_cues, generic_held, generic_hit,
    generic_layout, generic_release_is_click, held, klondike_family, motion_speed, redo_pressed,
    release, render_generic, run_clear, save_win, shared_auto_key, shared_click, shared_keys,
    shared_right_click, table_input, victory, Action, Appearance, DealMotion, FoundationMotion,
    GenericOutcome, GenericSpot, GenericTable, Gesture, Hints, History, InputStyle, Win, BTNS,
    RULES_BUTTON,
};
use macroquad::prelude::{get_time, is_key_down, is_key_pressed, KeyCode, Vec2};
use solgame_core::engine::Game as _;

pub(super) struct BoardFrame<'a> {
    pub(super) active: &'a mut GenericTable,
    pub(super) look: &'a mut Appearance,
    pub(super) keys: &'a mut bool,
    pub(super) confirm: &'a mut Option<Action>,
    pub(super) generic_down: &'a mut Option<(GenericSpot, Vec2)>,
    pub(super) clicks: &'a mut table_input::Clicks,
    pub(super) deal_motion: &'a mut DealMotion,
    pub(super) foundation_motion: &'a mut FoundationMotion,
    pub(super) next_auto: &'a mut f64,
    pub(super) session_auto: &'a mut bool,
    pub(super) cascade: &'a mut victory::PileCascade,
    pub(super) history_save_failed: &'a mut bool,
    pub(super) unrecorded_win: &'a mut bool,
}

/// Filtered input plus the physical button edges. A quick click can have both edges set.
pub(super) struct BoardInput {
    pub(super) pause: bool,
    pub(super) generic_auto_motion: bool,
    pub(super) other_pointer_input: bool,
    pub(super) raw_release: bool,
    pub(super) raw_press: bool,
    pub(super) raw_hold: bool,
    pub(super) left_pressed: bool,
    pub(super) left_down: bool,
    pub(super) left_released: bool,
    pub(super) interrupted: bool,
    /// A right press that nothing else wants.
    pub(super) right_allowed: bool,
    pub(super) right_down: bool,
    pub(super) right_released: bool,
    pub(super) request_hint: bool,
    pub(super) reduced_motion: bool,
    pub(super) menu_pauses_auto: bool,
    pub(super) key_count: usize,
    pub(super) mouse: Vec2,
}

pub(super) struct MoveFrame {
    #[cfg(all(feature = "accesskit", target_os = "linux"))]
    pub(super) reader_command: Option<bool>,
    klondike: bool,
    progress: Win,
    foundations: [usize; 4],
    was_holding: bool,
    undo: bool,
    action: Option<Action>,
}

/// Whether a release belongs to a press from before this frame. A quick click or
/// a tap on a touchpad has both edges in one frame.
fn ends_earlier_press(pressed: bool, released: bool) -> bool {
    released && !pressed
}

impl BoardFrame<'_> {
    pub(super) fn dispatch(
        &mut self,
        input: &BoardInput,
        prev_held: Option<held::Held>,
    ) -> MoveFrame {
        let klondike = klondike_family(&self.active.game);
        use KeyCode::*;
        let before_move = self.active.progress();
        let before_foundations = FoundationMotion::lengths(&self.active.game);
        self.active
            .set_supermove_speed(if input.reduced_motion || self.deal_motion.active() {
                0.
            } else {
                motion_speed::scale()
            });
        for (index, key) in [F2, F3, F4].into_iter().enumerate() {
            if is_key_pressed(key) {
                cycle_appearance(self.look, index);
            }
        }
        let pressed = is_key_pressed;
        let undo = pressed(U)
            || ((is_key_down(LeftControl) || is_key_down(RightControl))
                && pressed(chrome::Tool::Undo.code()));
        let was_holding = prev_held.is_some();
        let auto_toggle = !input.pause
            && !input.generic_auto_motion
            && !input.other_pointer_input
            && !ends_earlier_press(input.raw_press, input.raw_release)
            && !was_holding
            && self.generic_down.is_none()
            && (shared_auto_key(pressed, input.key_count, input.raw_press || input.raw_hold)
                || (input.key_count == 0
                    && input.left_pressed
                    && chrome::Tool::Auto.rect().contains(input.mouse)));
        let action = if auto_toggle {
            Some(Action::Auto)
        } else if redo_pressed() {
            Some(Action::Redo)
        } else if undo {
            Some(Action::Undo)
        } else if pressed(chrome::Tool::Replay.code()) {
            Some(Action::Restart)
        } else if pressed(chrome::Tool::New.code()) {
            Some(Action::New)
        } else if klondike && pressed(chrome::Tool::Finish.code()) {
            Some(Action::Finish)
        } else if self.active.klondike_draw().is_some() && pressed(chrome::Tool::Draw.code()) {
            Some(Action::Rules)
        } else {
            BTNS.iter()
                .chain(
                    self.active
                        .klondike_draw()
                        .is_some()
                        .then_some(&RULES_BUTTON),
                )
                .find(|(action, _, x, w)| {
                    input.left_pressed
                        && (*action != Action::Redo || self.active.can_redo())
                        && match action {
                            Action::Undo | Action::Redo | Action::Restart | Action::New => true,
                            Action::Finish => klondike,
                            Action::Rules => true,
                            Action::Auto => false,
                        }
                        && button_rect(*x, *w).contains(input.mouse)
                })
                .map(|button| button.0)
        };
        // Any command or key ends a drag; the cards go back.
        if pressed(Escape) || action.is_some() || input.key_count != 0 {
            *self.generic_down = None;
        }
        // A command from the keyboard shows where the keyboard is.
        if pressed(Escape) || (action.is_some() && !input.left_pressed) {
            *self.keys = true;
        }
        #[cfg(all(feature = "accesskit", target_os = "linux"))]
        let mut reader_command = (pressed(Escape) || action.is_some()).then_some(false);
        if pressed(Escape) {
            if self.confirm.take().is_none() {
                self.active.cancel();
            }
        } else if let Some(action) = action {
            if command(self.active, action, self.confirm) {
                self.deal_motion.begin(input.reduced_motion);
                // The opening motion starts at the source, not at an old layout.
                card_flight::with(|f| f.reset());
                *self.history_save_failed = false;
            }
        } else if self.confirm.is_none() {
            let effect = shared_keys(self.active, pressed, crate::toolkit::keys::shift());
            #[cfg(all(feature = "accesskit", target_os = "linux"))]
            if effect.handled() {
                use solgame_app::host::{navigation, Navigation};
                reader_command = Some(matches!(
                    navigation(pressed, false),
                    Some(Navigation::Pile(_) | Navigation::Depth(_))
                ));
            }
            if !effect.apply_focus_visibility(self.keys) {
                if input.right_allowed {
                    let plays = self.look.input != InputStyle::Drag;
                    fit_cues::set(generic_hit(self.active, input.mouse).map(|spot| {
                        fit_cues::Press::right(spot.zone, input.mouse, get_time(), plays)
                    }));
                } else if input.left_pressed {
                    *self.keys = false;
                    self.active.stop_finish();
                    *self.generic_down =
                        generic_hit(self.active, input.mouse).map(|spot| (spot, input.mouse));
                    fit_cues::set(
                        self.generic_down
                            .map(|(spot, at)| fit_cues::Press::left(spot.zone, at, get_time())),
                    );
                }
            }
            // Not chained to the press: a quick click can land both in one frame.
            if input.left_released {
                let click = generic_release_is_click(
                    self.active,
                    self.generic_down.map(|(_, origin)| origin),
                    input.mouse,
                    prev_held.is_some(),
                );
                match release(
                    self.generic_down.take(),
                    input.mouse,
                    prev_held.as_ref(),
                    |p| generic_hit(self.active, p),
                ) {
                    // A drag given up over its own pile is not a click.
                    Some(Gesture::Activate(spot)) if click => {
                        shared_click(self.active, spot, input.mouse, self.clicks, *self.look);
                    }
                    Some(Gesture::Transfer(from, to)) if self.look.input != InputStyle::Click => {
                        self.active.transfer(from, to)
                    }
                    _ => {}
                }
            }
        }
        self.end_fit_cues(input, action.is_some());
        if input.left_released {
            // A release swallowed by a command or Escape ends the press too.
            *self.generic_down = None;
        }
        if self.look.input != InputStyle::Click && input.left_down && self.confirm.is_none() {
            held::set(drag_held(
                prev_held,
                self.generic_down.map(|(_, press)| press),
                input.mouse,
                |press| {
                    self.generic_down
                        .and_then(|(spot, _)| generic_held(self.active, spot, press))
                },
            ));
        }
        MoveFrame {
            #[cfg(all(feature = "accesskit", target_os = "linux"))]
            reader_command,
            klondike,
            progress: before_move,
            foundations: before_foundations,
            was_holding,
            undo,
            action,
        }
    }
    /// The cards that fit stay lit while the button is down and the pointer still.
    /// A right button released before they were lit was a click.
    fn end_fit_cues(&mut self, input: &BoardInput, command: bool) {
        let Some(press) = fit_cues::press() else {
            return;
        };
        let stopped = command
            || input.key_count != 0
            || self.confirm.is_some()
            || (input.raw_press && press.is_right());
        let (down, released) = if press.is_right() {
            (input.right_down, input.right_released)
        } else {
            (input.left_down, input.left_released)
        };
        if !stopped
            && released
            && press.plays
            && !press.shows(get_time())
            && shared_right_click(self.active, press.at, *self.look)
        {
            *self.keys = false;
        }
        let dragged = !press.is_right() && press.moved(input.mouse);
        if stopped || released || !down || dragged {
            fit_cues::set(None);
        }
    }
    pub(super) fn tick(
        &mut self,
        input: &BoardInput,
        before: &MoveFrame,
        history: &std::io::Result<History>,
    ) {
        if self.look.auto_move
            && *self.session_auto
            && self.active.safe_home()
            // Not while moves are being redone: Auto would discard the rest.
            && !self.active.can_redo()
            && self.active.progress().attempt == before.progress.attempt
            && self.active.progress().moves > before.progress.moves
            && self.active.game.outcome() != GenericOutcome::Won
        {
            self.active.resume_autoplay();
        }
        self.active.set_forced_reveals(self.look.forced_reveals);
        self.active.set_animation_scale(motion_speed::scale());
        self.active.advance_autoplay(
            get_time(),
            input.pause
                || run_clear::active()
                || input.generic_auto_motion
                || input.interrupted
                || input.raw_hold
                || input.raw_release
                || input.left_pressed
                || before.was_holding
                || self.generic_down.is_some()
                || fit_cues::press().is_some()
                || self.deal_motion.active()
                || input.request_hint
                || self.confirm.is_some(),
        );
        let now = get_time();
        if input.menu_pauses_auto
            || input.interrupted
            || input.left_down
            || input.left_released
            || self.confirm.is_some()
            || self.deal_motion.active()
        {
            *self.next_auto = now + 0.22;
        } else if self.active.is_finishing() && now >= *self.next_auto {
            self.active.tick_finish();
            *self.next_auto = now + 0.22;
        }
        *self.session_auto = self.active.autoplay_enabled();
        if let Some(win) = self.active.observe_win() {
            *self.cascade = victory::PileCascade::new(
                &self.active.game,
                Some(generic_layout(self.active)),
                crate::view_options::current().win,
                input.reduced_motion,
            );
            *self.history_save_failed = !save_win(history, win, input.reduced_motion);
            *self.unrecorded_win |= *self.history_save_failed;
        }
        animate_table(self.active, self.deal_motion, input.reduced_motion);
    }
    pub(super) fn draw(
        &mut self,
        input: &BoardInput,
        before: &MoveFrame,
        checkpoint_status: Option<&str>,
        hints: &mut Hints,
    ) {
        let staged = self.active.supermove_frame().is_some();
        card_flight::with(|f| {
            if staged {
                // Discard the usual slab glide, including any drag release.
                f.reset();
            }
            f.set_back(self.look.back);
            f.begin(
                get_time(),
                !(staged
                    || input.reduced_motion
                    || self.cascade.active()
                    || self.deal_motion.active()),
            );
        });
        render_generic(
            self.active,
            *self.keys,
            *self.confirm,
            *self.look,
            *self.deal_motion,
        );
        draw_flights(self.look.face);
        // A card arriving on a Klondike home glints; Undo does not.
        if !before.klondike
            || before.undo
            || before.action == Some(Action::Undo)
            || input.reduced_motion
            || self.cascade.active()
            || self.deal_motion.active()
        {
            self.foundation_motion.clear();
        } else {
            self.foundation_motion.observe(
                before.foundations,
                FoundationMotion::lengths(&self.active.game),
                get_time(),
            );
            if self.confirm.is_none() {
                draw_foundation_motion(self.foundation_motion, get_time());
            }
        }
        if *self.history_save_failed {
            checkpoint_message("You won! Could not save local history. Your deal is unchanged.");
        }
        if let Some(status) = checkpoint_status {
            checkpoint_message(status);
        }
        if staged {
            hints.clear();
        } else {
            hints.render(
                input.request_hint,
                &self.active.game,
                generic_layout(self.active),
                None,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ends_earlier_press;

    #[test]
    fn a_click_within_one_frame_is_not_the_end_of_an_earlier_press() {
        assert!(!ends_earlier_press(true, true));
        assert!(ends_earlier_press(false, true));
        assert!(!ends_earlier_press(true, false));
    }
}
