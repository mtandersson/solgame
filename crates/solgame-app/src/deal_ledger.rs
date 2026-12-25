//! What is written down about the deal on the table while it is played: that it
//! got stuck or was given up, its save, its game's Auto choice and the money.
use super::{
    abandoned_on_replacement, apply_auto_policy, auto_policy, autosave, chrome, is_helped,
    recent_games, sound, view_options, AttemptId, GenericTable, History, RecordedScore, SpecGame,
    Store, Win,
};
use solgame_core::engine::Game as _;

/// An attempt, with its record once the player has made a move in it.
pub(super) type OpenAttempt = Option<(AttemptId, Option<Win>)>;

#[derive(Default)]
pub(super) struct Ledger {
    /// The deal was resumed at launch, so its first frame makes no sound.
    quiet_resume: bool,
    last_auto: Option<(SpecGame, bool)>,
    last_loss: Option<AttemptId>,
    last_played: Option<SpecGame>,
    /// The game on the table in the last frame, and whether it was won.
    last_slot: Option<(String, bool)>,
    /// The money of all other deals, and whether this one had help.
    vegas_total: Option<(AttemptId, Option<i64>, bool)>,
}

impl Ledger {
    pub(super) fn new(quiet_resume: bool) -> Self {
        Self {
            quiet_resume,
            ..Self::default()
        }
    }

    /// Read the money again: a deal was marked as helped, or records were reset.
    pub(super) fn forget_total(&mut self) {
        self.vegas_total = None;
    }

    /// Note what changed since the last frame, when `open` was on the table.
    pub(super) fn frame(
        &mut self,
        table: &mut GenericTable,
        open: &mut OpenAttempt,
        stuck: Option<Win>,
        history: &std::io::Result<History>,
        session_auto: &mut bool,
        audio: &mut sound::Player,
    ) {
        let variant = table.variant();
        if let Some(record) = stuck.filter(|r| Some(r.attempt) != self.last_loss) {
            self.last_loss = Some(record.attempt);
            if let Ok(history) = history {
                if let Err(error) = history.record_lost(record) {
                    eprintln!("Could not record stuck deal: {error}");
                }
            }
        }
        view_options::follow(variant.id());
        // Per-patience Auto memory (#506): note only a change the player made on
        // the same patience, never what a table merely started with.
        let auto_now = table.autoplay_enabled();
        chrome::set_auto(auto_now);
        if self.last_auto == Some((variant, !auto_now)) {
            auto_policy::remember(variant.id(), auto_now);
        }
        self.last_auto = Some((variant, auto_now));
        recent_games::observe_launch(&mut self.last_played, variant);

        // A deal replaced after at least one move, unwon, is recorded as abandoned.
        // Moves made only by Auto do not count; autosave still keeps them.
        let (id, record) = table.attempt_state();
        let previous = open.replace((id, record.filter(|_| table.counts_as_played())));
        if let (Some(record), Ok(history)) = (abandoned_on_replacement(previous, *open), history) {
            if let Err(error) = history.record_abandoned(record) {
                eprintln!("Could not save abandoned deal: {error}");
            }
        }
        let replaced = previous
            .map(|(old, _)| old)
            .filter(|old| *old != id && table.game.move_count() == 0);
        self.drop_ended_save(table, id, replaced);
        let moves = table.game.move_count();
        if std::mem::take(&mut self.quiet_resume) {
            audio.remember(id, moves, stuck.is_some());
        } else {
            audio.observe(id, moves, stuck.is_some(), table.game.is_won());
        }
        // A fresh deal under a non-default Auto policy (#506). Deals that were
        // resumed with moves keep what they saved.
        if replaced.is_some() {
            apply_auto_policy(table, session_auto);
        }
        self.show_total(table, id, history);
    }

    /// A deal that was won, or that a fresh one replaced, leaves its slot.
    fn drop_ended_save(
        &mut self,
        table: &GenericTable,
        id: AttemptId,
        replaced: Option<AttemptId>,
    ) {
        if !view_options::current().autosave {
            return;
        }
        let game = table.game.spec().id.as_str();
        let won = table.game.is_won();
        let last = self.last_slot.replace((game.to_owned(), won));
        let Some((previous, was_won)) = last else {
            return;
        };
        let just_won = previous == game && !was_won && won;
        if let Some(ended) = just_won.then_some(id).or(replaced) {
            if let Ok(store) = Store::for_game(game) {
                if let Err(error) = autosave::discard_attempt(&store, game, ended) {
                    eprintln!("Keeping unreadable save: {error}");
                }
            }
        }
    }

    fn show_total(
        &mut self,
        table: &GenericTable,
        id: AttemptId,
        history: &std::io::Result<History>,
    ) {
        let progress = table.progress();
        if !matches!(progress.score, Some(RecordedScore::Vegas(_))) {
            return;
        }
        if self.vegas_total.is_none_or(|(deal, ..)| deal != id) {
            let others = history.as_ref().ok().and_then(|h| h.vegas_total(id).ok());
            self.vegas_total = Some((id, others, is_helped(history, &progress)));
        }
        chrome::set_vegas_total(
            self.vegas_total
                .and_then(|(_, others, helped)| Some((others?, helped))),
        );
    }
}
