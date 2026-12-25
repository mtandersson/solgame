//! A small play-area menu of the commands people reach for most (#491).
//!
//! It opens with Ctrl+right-click or the Menu key / Ctrl+Enter, so it never
//! takes the plain right-click (quick move). It is modal: the press that opens
//! or dismisses it, and Enter on an item, are consumed here and cannot play a
//! card, and a chosen item runs through the same path as the menu bar.
use crate::screen_reader::scene;
use crate::{
    art::{plate, rgb, words},
    chrome::{self, Tool},
    palette::palette,
};
use macroquad::prelude::*;

const ITEMS: [Tool; 8] = [
    Tool::Help,
    Tool::PileHelp,
    Tool::Overview,
    Tool::Pause,
    Tool::Look,
    Tool::Daily,
    Tool::History,
    Tool::SelectDeal,
];
const W: f32 = 270.;
const ROW: f32 = 27.;
const PAD: f32 = 6.;

pub enum Outcome {
    Open,
    Close,
}

pub struct ContextMenu {
    at: Vec2,
    focus: usize,
    last_mouse: Option<Vec2>,
}

fn ctrl() -> bool {
    is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl)
}

/// True when this frame asks to open the menu: Ctrl+right-click, the Menu key,
/// or Ctrl+Enter. Plain right-click is left alone for quick moves.
pub fn open_requested() -> bool {
    (is_mouse_button_pressed(MouseButton::Right) && ctrl())
        || is_key_pressed(KeyCode::Menu)
        || (ctrl() && is_key_pressed(KeyCode::Enter))
}

fn size() -> Vec2 {
    vec2(W, ITEMS.len() as f32 * ROW + 2. * PAD)
}

impl ContextMenu {
    /// Open at the pointer, kept inside the board canvas.
    pub fn open(mouse: Vec2) -> Self {
        let s = size();
        Self {
            at: vec2(
                mouse.x.clamp(8., 1000. - s.x - 8.),
                mouse.y.clamp(8., 680. - s.y - 8.),
            ),
            focus: 0,
            last_mouse: Some(mouse),
        }
    }

    fn rect(&self) -> Rect {
        let s = size();
        Rect::new(self.at.x, self.at.y, s.x, s.y)
    }

    fn row(&self, index: usize) -> Rect {
        Rect::new(
            self.at.x + PAD,
            self.at.y + PAD + index as f32 * ROW,
            W - 2. * PAD,
            ROW,
        )
    }

    /// One frame of input. A chosen command is queued like a menu-bar choice.
    pub fn input(&mut self, mouse: Vec2, pressed: bool) -> Outcome {
        use KeyCode::*;
        if is_key_pressed(Escape) || is_key_pressed(Menu) {
            return Outcome::Close;
        }
        let step = |key| is_key_pressed(key) as isize;
        self.focus = self
            .focus
            .saturating_add_signed(step(Down) - step(Up))
            .min(ITEMS.len() - 1);
        // The pointer picks a row only while it moves, so the arrows still work.
        if self.last_mouse.replace(mouse) != Some(mouse) {
            if let Some(i) = (0..ITEMS.len()).find(|&i| self.row(i).contains(mouse)) {
                self.focus = i;
            }
        }
        // Any press outside the menu dismisses it, whichever button made it.
        let outside_press = (pressed
            || is_mouse_button_pressed(MouseButton::Right)
            || is_mouse_button_pressed(MouseButton::Middle))
            && !self.rect().contains(mouse);
        if outside_press {
            return Outcome::Close;
        }
        let chosen = if is_key_pressed(Enter) || is_key_pressed(Space) {
            Some(self.focus)
        } else if pressed {
            (0..ITEMS.len()).find(|&i| self.row(i).contains(mouse))
        } else {
            None
        };
        match chosen {
            // A command the menu bar would not offer right now stays put.
            Some(i) if !chrome::available(ITEMS[i]) => Outcome::Open,
            Some(i) => {
                chrome::invoke(ITEMS[i]);
                Outcome::Close
            }
            None => Outcome::Open,
        }
    }

    pub fn draw(&self) {
        let p = palette();
        let r = self.rect();
        scene::cover();
        plate(
            Rect::new(r.x - 2., r.y - 2., r.w + 4., r.h + 4.),
            8.,
            rgb(p.border),
        );
        plate(r, 7., rgb(p.surface));
        for (i, tool) in ITEMS.iter().enumerate() {
            let row = self.row(i);
            if i == self.focus {
                plate(row, 4., rgb(p.selected));
            }
            let (label, key) = chrome::menu_text(*tool);
            scene::command(None, "", row, i == self.focus, chrome::available(*tool));
            let ink = if chrome::available(*tool) {
                p.ink
            } else {
                p.muted
            };
            words(label, row.x + 8., row.y + 19., 15., rgb(ink));
            let w = crate::art::text_width(&key, 12.);
            words(&key, row.x + row.w - w - 8., row.y + 19., 12., rgb(p.muted));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_stays_inside_the_canvas_wherever_it_opens() {
        for (x, y) in [(0., 0.), (999., 684.), (500., 300.), (-20., 700.)] {
            let menu = ContextMenu::open(vec2(x, y));
            let r = menu.rect();
            assert!(r.x >= 0. && r.right() <= 1000. && r.y >= 0. && r.bottom() <= 685.);
            for i in 0..ITEMS.len() {
                let row = menu.row(i);
                assert!(row.x >= r.x && row.right() <= r.right());
                assert!(row.y >= r.y && row.bottom() <= r.bottom());
            }
        }
    }

    #[test]
    fn every_listed_command_has_menu_text() {
        for tool in ITEMS {
            let (label, key) = chrome::menu_text(tool);
            assert!(!label.is_empty() && !key.is_empty());
        }
    }
}
