//! The active table after an interface has handled its menus and dialogs.
//! Each interface owns its event loop, input translation and drawing.
use crate::{command_with, deal_number::DealNumberSource, is_helped, motion_speed, series, Action};
use solgame_app::{
    generic_table::{GenericTable, Spot},
    history::{AttemptId, History, Win, WinStats},
};
use std::{io, time::Duration};

/// The desktop's short right-click deadline, shared by the terminal.
pub(crate) const RIGHT_CLICK_HOLD: Duration = Duration::from_millis(220);

/// The pointer, not any keyboard selection, determines the source.
/// All frontends use the same configured foundation-first quick move.
pub(crate) fn right_click_at(
    table: &mut GenericTable,
    spot: Spot,
    look: crate::Appearance,
) -> bool {
    if look.input == crate::appearance::InputStyle::Drag {
        return false;
    }
    let home = look.right_foundation.unwrap_or(table.safe_home());
    table.begin_command();
    table.quick_move_at(spot, home, look.right_tableau)
}

/// History and series results for the interface presenting a win.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Saved {
    /// The game's stats ahead of this win.
    pub before: Option<WinStats>,
    pub saved: bool,
    /// False when the history already held this attempt.
    pub recorded: bool,
    pub series: bool,
    /// Its hidden cards were shown.
    pub helped: bool,
    /// It was played with the warning about lost deals on.
    pub warned: bool,
}

pub(crate) trait Frontend {
    /// Only interfaces showing personal bests need to read the old summary.
    const SHOW_RECORDS: bool;

    fn controls(
        &mut self,
    ) -> (
        &mut GenericTable,
        &mut Option<Action>,
        &dyn DealNumberSource,
    );
    fn history(&self) -> &io::Result<History>;
    fn deal_replaced(&mut self);
    fn show_win(&mut self, win: Win, result: Saved);

    fn handle_action(&mut self, action: Action) {
        let (table, confirm, numbers) = self.controls();
        table.begin_command();
        if command_with(numbers, table, action, confirm) {
            self.deal_replaced();
        }
    }

    /// The caller supplies its clock and whether its UI currently blocks Auto.
    fn advance_auto(
        &mut self,
        previous: (AttemptId, usize),
        enabled: bool,
        forced_reveals: bool,
        now: f64,
        blocked: bool,
    ) {
        let (table, _, _) = self.controls();
        // Only a new move on the same deal can wake Auto after undo.
        // Never discard the rest of a redo sequence.
        let (attempt, moves) = table.move_stamp();
        if enabled
            && table.safe_home()
            && !table.can_redo()
            && attempt == previous.0
            && moves > previous.1
            && !table.game.is_won()
        {
            table.resume_autoplay();
        }
        table.set_forced_reveals(forced_reveals);
        table.set_animation_scale(motion_speed::scale());
        table.advance_autoplay(now, blocked);
    }

    fn settle_win(&mut self) {
        let Some(win) = self.controls().0.observe_win() else {
            return;
        };
        let history = self.history();
        let store = history.as_ref().ok();
        let before = if Self::SHOW_RECORDS {
            store
                .and_then(|s| s.summary().ok())
                .map(|s| s.for_variant(win.deal.variant))
        } else {
            None
        };
        let saved = history
            .as_ref()
            .map_err(ToString::to_string)
            .and_then(|store| store.record(win).map_err(|error| error.to_string()));
        if let Err(error) = &saved {
            eprintln!("Could not save local game history: {error}");
        }
        let helped = is_helped(history, &win);
        let result = Saved {
            before,
            saved: saved.is_ok(),
            recorded: matches!(saved, Ok(true)),
            series: series::note_win(&win, helped),
            helped,
            warned: Self::SHOW_RECORDS && store.is_some_and(|s| s.is_warned(win.attempt)),
        };
        self.show_win(win, result);
    }
}

#[cfg(test)]
pub(crate) fn play_until(table: &mut GenericTable, stop: impl Fn(&GenericTable) -> bool) {
    use solgame_core::engine::{Action as EngineAction, ZoneRole};
    let tableau = table.game.spec().zones_of(ZoneRole::Tableau);
    let homes = table.game.spec().zones_of(ZoneRole::Foundation);
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    // Play the shared winning deal until the requested position.
    for token in include_str!("../../solgame-core/tests/fixtures/seed-5.replay").split_whitespace()
    {
        if stop(table) {
            break;
        }
        let action = match token.split_once('>') {
            None => EngineAction::Draw,
            Some((from, to)) => {
                let (name, index) = from.split_once('.').map_or((from, None), |(n, i)| {
                    (n, Some(i.parse::<usize>().unwrap() - 1))
                });
                let zone = |name: &str| match name {
                    "W" => waste,
                    "C" | "D" | "H" | "S" => *homes
                        .iter()
                        .find(|zone| {
                            table.game.spec().zones[zone.index()]
                                .fixed_suit
                                .is_some_and(|suit| format!("{suit:?}").starts_with(name))
                        })
                        .unwrap(),
                    n => tableau[n.parse::<usize>().unwrap() - 1],
                };
                let (from, to) = (zone(name), zone(to));
                let count = index.map_or(1, |index| table.game.zone(from).len() - index);
                EngineAction::Move {
                    from,
                    to,
                    count: count as u8,
                }
            }
        };
        table.execute(action).unwrap();
    }
}
