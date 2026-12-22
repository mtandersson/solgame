//! Saving and continuing a deal by hand: the keys, the buttons and the question.

use crate::art::{rgb, words};
use crate::palette::palette;
use crate::{appearance, chrome, dialog_style, shortcut_button, viewport};
use macroquad::prelude::*;
use solgame_app::host::{self, CheckpointCommand, Dialogs};

pub(crate) const SAVE_RECT: Rect = chrome::Tool::Save.rect();
pub(crate) const RESUME_RECT: Rect = chrome::Tool::Resume.rect();
pub(crate) const CHECKPOINT_PANEL: Rect = Rect::new(240., 246., 520., 193.);

pub(crate) fn checkpoint_frame() -> viewport::ModalFrame {
    viewport::ModalFrame::for_window(
        CHECKPOINT_PANEL.size(),
        CHECKPOINT_PANEL.h,
        CHECKPOINT_PANEL.point(),
    )
}
pub(crate) const CHECKPOINT_CANCEL: Rect = Rect::new(265., 374., 142., 40.);
pub(crate) const CHECKPOINT_CONFIRM: Rect = Rect::new(547., 374., 188., 40.);

pub(crate) fn accept_checkpoint(dialogs: &mut Dialogs, request: CheckpointCommand) -> bool {
    dialogs.confirm(request, appearance::confirm_abandon())
}

pub(crate) fn checkpoint_input(
    pending: Option<CheckpointCommand>,
    save_key: bool,
    resume_key: bool,
    escape: bool,
    filtered_click: bool,
    mouse: Vec2,
    dialog_mouse: Vec2,
) -> (Option<CheckpointCommand>, bool) {
    if escape {
        return (None, true);
    }
    if filtered_click
        && pending.is_some()
        && (CHECKPOINT_CANCEL.contains(dialog_mouse) || !CHECKPOINT_PANEL.contains(dialog_mouse))
    {
        return (None, true);
    }
    let shortcut = if save_key {
        Some((chrome::Tool::Save.code(), false))
    } else if resume_key {
        Some((chrome::Tool::Resume.code(), false))
    } else {
        None
    };
    let clicked = if !filtered_click {
        None
    } else if let Some(command) = pending {
        CHECKPOINT_CONFIRM
            .contains(dialog_mouse)
            .then_some(command.tool())
    } else if SAVE_RECT.contains(mouse) {
        Some(chrome::Tool::Save)
    } else if RESUME_RECT.contains(mouse) {
        Some(chrome::Tool::Resume)
    } else {
        None
    };
    let commands = host::Commands {
        enabled: &[chrome::Tool::Save, chrome::Tool::Resume],
        toggles: &[],
    };
    (
        commands
            .resolve(clicked, shortcut)
            .and_then(CheckpointCommand::from_tool),
        false,
    )
}

pub(crate) fn checkpoint_dialog(request: CheckpointCommand) {
    let frame = checkpoint_frame();
    let mouse = frame.cursor();
    frame.paint(|| {
        frame.scrim(dialog_style::SCRIM);
        checkpoint_body(request, mouse);
    });
}

pub(crate) fn checkpoint_body(request: CheckpointCommand, mouse: Vec2) {
    dialog_style::panel(CHECKPOINT_PANEL);
    let (heading, keys, confirm) = match request {
        CheckpointCommand::Save => (
            "Save current deal",
            "F11 confirms · Esc cancels",
            "Save deal",
        ),
        CheckpointCommand::Resume => (
            "Continue saved deal",
            "F12 confirms · Esc cancels",
            "Continue deal",
        ),
    };
    words(heading, 266., 289., 31., rgb(palette().ink));
    words(request.prompt(), 266., 325., 20., rgb(palette().ink));
    words(keys, 266., 351., 17., rgb(palette().muted));
    shortcut_button(CHECKPOINT_CANCEL, "Cancel", 20., mouse);
    dialog_style::button(CHECKPOINT_CONFIRM, confirm, 20., true, false, mouse);
}
