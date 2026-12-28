//! Browser persistence and close warnings must be current on every frame.
use super::*;
pub(super) use solgame_app::files::load;
use solgame_app::platform::{closing, Closing};
pub(super) fn restore(
    enabled: bool,
    history: &std::io::Result<History>,
) -> Result<Option<PreparedCheckpoint>, String> {
    autosave::TableFile::for_user().restore(enabled, history)
}
pub(super) fn handle_restart(restart: &mut bool) {
    if std::mem::take(restart) {
        solgame_app::platform::restart();
    }
}
fn warn(dialog: Option<&Dialog>, deal: Closing) {
    closing(
        if matches!(dialog,Some(Dialog::Play(open)) if open.unsaved()) {
            Closing::Loses
        } else {
            deal
        },
    );
}
pub(super) fn start_frame(dialog: Option<&Dialog>) {
    view_options::sync_fullscreen();
    warn(dialog, Closing::LosesNothing);
}
pub(super) struct Session(autosave::TableFile);
impl Session {
    pub(super) fn new() -> Self {
        Self(autosave::TableFile::for_user())
    }
    pub(super) fn update(&mut self, table: &GenericTable, focused: bool, dialog: Option<&Dialog>) {
        view_options::sync_fullscreen();
        let deal = self
            .0
            .update(open_deal(table), focused, view_options::current().autosave);
        warn(dialog, deal);
    }
}
/// The deal a browser must keep while it is played: unfinished, with moves.
fn open_deal(table: &GenericTable) -> Option<Result<solgame_core::engine::save::SaveGame, String>> {
    let open = table.game.outcome() == GenericOutcome::Playing && table.attempt_state().1.is_some();
    open.then(|| current_save(table))
}
