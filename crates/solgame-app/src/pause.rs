//! Explicit Pause/Resume for the current deal (#493).
//!
//! Window focus loss and modal dialogs already stop the clock (#171). This is
//! the player's own, additional pause: it survives regaining focus, freezes the
//! clock, Auto and every gesture, and hides the cards until it is lifted.
use crate::{
    art::{centered, plate, rgb},
    palette::palette,
};
use macroquad::prelude::*;

#[derive(Default)]
pub struct Pause {
    active: bool,
}

/// Nominal board position of the dialog; the modal frame keeps it there when
/// the window is large enough and shrinks it to fit a small one.
const ORIGIN: Vec2 = vec2(350., 250.);
const SIZE: Vec2 = vec2(300., 200.);
pub const BUTTON: Rect = Rect::new(425., 352., 150., 44.);

fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::for_window(SIZE, SIZE.y, ORIGIN)
}

impl Pause {
    pub fn active(&self) -> bool {
        self.active
    }

    /// Pause if `allowed` (no modal, no victory, no deal animation); true when paused.
    pub fn request(&mut self, allowed: bool) -> bool {
        self.active |= allowed;
        self.active
    }

    pub fn clear(&mut self) {
        self.active = false;
    }

    /// Whether the clock and Auto must stand still: the player's pause or any
    /// automatic one (focus lost, a modal open).
    pub fn frozen(&self, automatic: bool) -> bool {
        self.active || automatic
    }

    /// One frame of the paused screen; true when the player asked to resume.
    /// That press or key is consumed here, so it cannot also act on a card.
    pub fn resume_requested(pressed: bool) -> bool {
        let mouse = frame().cursor();
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        (is_key_pressed(KeyCode::P) && !ctrl)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
            || (pressed && BUTTON.contains(mouse))
    }
}

/// True when this frame's key press asks to pause (plain P; Ctrl+P is Pile help).
pub fn key_pressed() -> bool {
    let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    is_key_pressed(KeyCode::P) && !ctrl
}

/// Cover the board so a pause cannot be used to study the deal.
pub fn draw() {
    let frame = frame();
    let mouse = frame.cursor();
    frame.paint(|| {
        frame.scrim(Color::new(0.03, 0.06, 0.04, 1.));
        let plate_rect = Rect::new(ORIGIN.x, ORIGIN.y, SIZE.x, SIZE.y);
        let cx = ORIGIN.x + SIZE.x / 2.;
        plate(plate_rect, 7., rgb(palette().surface));
        centered("Paused", cx, ORIGIN.y + 62., 34., rgb(palette().ink));
        plate(
            BUTTON,
            5.,
            rgb(if BUTTON.contains(mouse) {
                palette().selected
            } else {
                palette().button
            }),
        );
        centered(
            "Resume (P)",
            BUTTON.center().x,
            BUTTON.center().y + 8.,
            23.,
            if BUTTON.contains(mouse) {
                rgb(palette().ink)
            } else {
                WHITE
            },
        );
        centered(
            "Time and Auto are stopped",
            cx,
            ORIGIN.y + 178.,
            16.,
            rgb(palette().muted),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_and_button_fit_every_window_shape() {
        let panel = Rect::new(ORIGIN.x, ORIGIN.y, SIZE.x, SIZE.y);
        crate::viewport::assert_modal_fits(
            |client| crate::viewport::ModalFrame::at(client, SIZE, SIZE.y, ORIGIN),
            &[panel, BUTTON],
        );
        assert!(panel.contains(BUTTON.point()) && panel.contains(BUTTON.point() + BUTTON.size()));
    }

    #[test]
    fn manual_pause_survives_focus_changes_and_only_resumes_explicitly() {
        let mut pause = Pause::default();
        assert!(!pause.frozen(false));
        assert!(pause.frozen(true), "automatic pauses still freeze");
        assert!(
            !pause.request(false),
            "not allowed during a modal or victory"
        );
        assert!(pause.request(true));
        assert!(pause.frozen(false), "regaining focus does not resume");
        pause.clear();
        assert!(!pause.frozen(false));
    }

    #[test]
    fn pausing_twice_is_idempotent_and_a_refusal_never_clears_it() {
        let mut pause = Pause::default();
        assert!(pause.request(true));
        assert!(pause.request(true));
        assert!(pause.request(false), "a later refusal keeps the pause");
    }

    #[test]
    fn resume_button_is_inside_the_panel() {
        let plate = Rect::new(350., 250., 300., 200.);
        assert!(
            plate.contains(BUTTON.point()) && plate.contains(vec2(BUTTON.right(), BUTTON.bottom()))
        );
    }
}
