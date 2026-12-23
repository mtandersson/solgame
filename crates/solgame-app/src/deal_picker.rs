use crate::palette::palette;
use crate::{
    art::{plate, rgb, text_width, words},
    dialog_style,
    variant::Variant,
};
use macroquad::prelude::*;
use solgame_core::scoring::Mode;

/// Capped frame (#577): is centred in the window at its design size and
/// shrinks to fit a small one, with its own pointer mapping.
const PANEL: Rect = Rect::new(210., 192., 580., 254.);

fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::for_window(PANEL.size(), PANEL.h, PANEL.point())
}

const START: Rect = Rect::new(240., 379., 158., 38.);
const RANDOM: Rect = Rect::new(414., 379., 164., 38.);
const CANCEL: Rect = Rect::new(594., 379., 166., 38.);

fn title(variant: Variant, mode: Mode) -> &'static str {
    match (variant, mode) {
        (Variant::DRAW_ONE, Mode::Vegas) => "Klondike Vegas · Draw 1",
        (Variant::DRAW_THREE, Mode::Vegas) => "Klondike Vegas · Draw 3",
        (Variant::DRAW_ONE, Mode::Standard) => "Klondike Standard · Draw 1",
        (Variant::DRAW_THREE, Mode::Standard) => "Klondike Standard · Draw 3",
        _ => variant.title(),
    }
}

pub fn current_identity(variant: Variant, seed: u64, active_mode: Mode) -> String {
    // Keep the existing clipboard format except when the active rules differ.
    let mode = if active_mode == Mode::Vegas {
        Mode::Vegas
    } else {
        Mode::None
    };
    format!("{} #{seed}", title(variant, mode))
}

pub fn next_title(variant: Variant, next_mode: Mode) -> &'static str {
    title(variant, next_mode)
}

/// New deals get a number of at most nine digits, short enough to read and type.
const RANDOM_DEALS: u64 = 999_999_999;

/// The number of a new deal, never `current` (#863).
pub fn random_deal(current: Option<u64>) -> u64 {
    // Tests play known deals: the source is replaced by a count.
    let random = if cfg!(test) {
        current.unwrap_or(0)
    } else {
        solgame_app::platform::random()
    };
    deal_from(random, current)
}

fn deal_from(random: u64, current: Option<u64>) -> u64 {
    let deal = random % RANDOM_DEALS + 1;
    if current == Some(deal) {
        deal % RANDOM_DEALS + 1
    } else {
        deal
    }
}

pub enum Outcome {
    Waiting,
    Cancel,
    Start(u64),
}
pub struct Picker {
    /// What F2 deals; kept, so that a second press confirms the same deal.
    random: u64,
    text: String,
    replace: bool,
    invalid: bool,
    pending: Option<u64>,
}
impl Picker {
    pub fn new(current: u64) -> Self {
        Self {
            random: random_deal(Some(current)),
            text: current.to_string(),
            replace: true,
            invalid: false,
            pending: None,
        }
    }
    fn edit(&mut self, c: Option<char>) {
        self.pending = None;
        self.invalid = false;
        if self.replace {
            self.text.clear();
            self.replace = false;
        }
        if let Some(c) = c {
            // Normalize leading zeroes, and keep an invalid sentinel for overflow
            // so a truncated prefix can never start a different deal.
            if self.text == "0" && c.is_ascii_digit() {
                self.text.clear();
            }
            if self.text.len() < 21 {
                self.text.push(c);
            }
        } else {
            self.text.pop();
        }
    }
    fn submit(&mut self, random: bool, confirm: bool) -> Outcome {
        let seed = if random {
            self.random
        } else if let Some(n) = self.pending {
            n
        } else if let Some(n) = self
            .text
            .bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| self.text.parse().ok())
            .flatten()
        {
            n
        } else {
            self.invalid = true;
            return Outcome::Waiting;
        };
        if confirm && self.pending != Some(seed) {
            self.text = seed.to_string();
            self.pending = Some(seed);
            self.invalid = false;
            self.replace = true;
            Outcome::Waiting
        } else {
            Outcome::Start(seed)
        }
    }
    pub fn input(&mut self, click: bool, confirm: bool) -> Outcome {
        let mouse = frame().cursor();
        if is_key_pressed(KeyCode::Escape) || click && CANCEL.contains(mouse) {
            return Outcome::Cancel;
        }
        let random = is_key_pressed(KeyCode::F2) || click && RANDOM.contains(mouse);
        if is_key_pressed(KeyCode::Backspace) {
            self.edit(None);
        }
        while let Some(c) = get_char_pressed() {
            if !c.is_control() {
                self.edit(Some(c));
            }
        }
        if random
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::KpEnter)
            || click && START.contains(mouse)
        {
            return self.submit(random, confirm);
        }
        Outcome::Waiting
    }
    pub fn draw(&self, title: &str) {
        let frame = frame();
        let mouse = frame.cursor();
        frame.paint(|| {
            frame.scrim(dialog_style::SCRIM);
            self.paint(title, mouse);
        });
    }

    fn paint(&self, title: &str, mouse: Vec2) {
        dialog_style::panel(PANEL);
        let heading = format!("Select deal · {title}");
        let size = (26. * (520. / text_width(&heading, 26.).max(1.)).min(1.)).floor();
        words(&heading, 240., 239., size, rgb(palette().ink));
        plate(
            Rect::new(240., 259., 520., 47.),
            6.,
            rgb(if self.replace {
                palette().selected
            } else {
                palette().bar
            }),
        );
        let visible: String = self
            .text
            .chars()
            .rev()
            .take(22)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        words(&visible, 254., 291., 24., rgb(palette().ink));
        let prompt = if self.invalid {
            "Enter digits only, from 0 to 18446744073709551615."
        } else if self.pending.is_some() {
            "Replace the current deal? Press Enter to confirm."
        } else {
            "Type a deal number, then press Enter."
        };
        let ink = if self.invalid {
            dialog_style::red(palette())
        } else {
            palette().ink
        };
        words(prompt, 240., 344., 18., rgb(ink));
        dialog_style::button(
            START,
            if self.pending.is_some() {
                "Confirm"
            } else {
                "Start deal"
            },
            18.,
            true,
            false,
            mouse,
        );
        dialog_style::button(RANDOM, "Random (F2)", 18., false, false, mouse);
        dialog_style::button(CANCEL, "Cancel (Esc)", 18., false, false, mouse);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_buttons_fit_every_window_shape() {
        let parts = [START, RANDOM, CANCEL];
        for part in parts {
            assert!(PANEL.contains(part.point()) && PANEL.contains(part.point() + part.size()));
        }
        crate::viewport::assert_modal_fits(
            |client| crate::viewport::ModalFrame::at(client, PANEL.size(), PANEL.h, PANEL.point()),
            &[PANEL, START, RANDOM, CANCEL],
        );
    }
    #[test]
    fn invalid_or_out_of_range_input_cannot_replace_the_deal() {
        for text in ["", "-2", "+3", " 5", "0x20", "18446744073709551616", "1a"] {
            let mut p = Picker::new(37);
            p.text = text.into();
            assert!(matches!(p.submit(false, false), Outcome::Waiting));
            assert!(p.invalid);
        }
    }
    #[test]
    fn edits_disarm_confirmation_and_random_confirms_the_same_deal() {
        let mut p = Picker::new(u64::MAX);
        assert_eq!(p.text, u64::MAX.to_string());
        assert!(matches!(p.submit(false, true), Outcome::Waiting));
        p.edit(Some('7'));
        assert!(matches!(p.submit(false, true), Outcome::Waiting));
        assert!(matches!(p.submit(false, true), Outcome::Start(7)));
        let random = p.random;
        assert!(matches!(p.submit(true, true), Outcome::Waiting));
        assert_eq!(p.text, random.to_string());
        assert!(matches!(p.submit(true, true), Outcome::Start(n) if n == random));
    }
    #[test]
    fn a_random_deal_is_short_and_differs_from_the_one_on_the_table() {
        for random in [0, 41, RANDOM_DEALS - 1, RANDOM_DEALS, u64::MAX] {
            let deal = deal_from(random, None);
            assert!((1..=RANDOM_DEALS).contains(&deal));
            let other = deal_from(random, Some(deal));
            assert!((1..=RANDOM_DEALS).contains(&other) && other != deal);
        }
        use solgame_app::platform::random;
        assert_ne!(random(), random());
    }
}
