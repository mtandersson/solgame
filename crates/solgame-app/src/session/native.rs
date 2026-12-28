//! Desktop persistence is handled at explicit save and shutdown points.
use super::{Dialog, GenericTable};
pub(super) use crate::autosave::restore_last as restore;
pub(super) fn load() {}
pub(super) fn start_frame(_: Option<&Dialog>) {}
pub(super) fn handle_restart(_: &mut bool) {}
pub(super) struct Session;
impl Session {
    pub(super) fn new() -> Self {
        Self
    }
    pub(super) fn update(&mut self, _: &GenericTable, _: bool, _: Option<&Dialog>) {}
}
