//! Optional, read-only pile explanations. The UI resolves hover/focus using
//! its existing hit targets; this module neither handles input nor makes moves.
use crate::art::{rgb, text_width, words};
use macroquad::prelude::{draw_rectangle, Rect, Vec2};
use solgame_app::board::Zone;
use solgame_app::klondike_game::KlondikeGame as Game;
use solgame_core::{freecell, DrawProfile, KlondikeLayout};

#[derive(Debug, Default)]
pub struct PileHelp {
    enabled: bool,
}

impl PileHelp {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    pub fn guidance(&self, board: Board<'_>, context: Context) -> Option<Guidance> {
        if !self.enabled {
            return None;
        }
        let zone = context.hover.or(context.keyboard_focus)?;
        match board {
            Board::Klondike(game) => klondike(game, zone),
            Board::FreeCell(game) => freecell(game, zone),
        }
    }
}

pub enum Board<'a> {
    Klondike(&'a Game),
    FreeCell(&'a solgame_app::freecell_game::FreecellGame),
}

impl Board<'_> {
    pub fn supported(&self) -> bool {
        match self {
            Self::Klondike(game) => matches!(
                game.layout(),
                KlondikeLayout::Classic | KlondikeLayout::Thoughtful
            ),
            Self::FreeCell(game) => game.profile() == freecell::Profile::Classic,
        }
    }
}

#[derive(Default)]
struct Modality {
    pointer: Option<Vec2>,
    keyboard: bool,
}

impl Modality {
    fn observe(&mut self, pointer: Vec2, keyboard_navigation: bool) {
        if self.pointer != Some(pointer) {
            self.keyboard = false;
        }
        self.pointer = Some(pointer);
        if keyboard_navigation {
            self.keyboard = true;
        }
    }
}

thread_local! {
    static MODALITY: std::cell::RefCell<Modality> = Default::default();
    static SESSION: std::cell::RefCell<PileHelp> = Default::default();
}

pub fn toggle() {
    SESSION.with(|help| help.borrow_mut().toggle());
}

pub fn menu_label() -> &'static str {
    SESSION.with(|help| {
        if help.borrow().enabled() {
            "Pile help: On"
        } else {
            "Pile help: Off"
        }
    })
}

pub fn observe_input(pointer: Vec2, keyboard_navigation: bool) {
    MODALITY.with(|mode| mode.borrow_mut().observe(pointer, keyboard_navigation));
}

pub fn show(board: Board<'_>, mut context: Context) {
    if context.keyboard_focus.is_some() && MODALITY.with(|mode| mode.borrow().keyboard) {
        context.hover = None;
    }
    SESSION.with(|help| {
        let help = help.borrow();
        if !help.enabled() || !crate::view_options::current().status {
            return;
        }
        let visible = crate::viewport::visible();
        let strip = Rect::new(
            visible.x + 420.,
            crate::chrome::status_top() + 1.,
            visible.w - 557.,
            18.,
        );
        if let Some(guidance) = help.guidance(board, context) {
            guidance.draw(strip);
        } else {
            words(
                "Pile help: On",
                strip.x + 8.,
                strip.y + 13.,
                14.,
                rgb(0x1b2430),
            );
        }
    });
}

#[derive(Default)]
pub struct Context {
    pub hover: Option<Zone>,
    /// Supply only while the board visibly has keyboard focus.
    pub keyboard_focus: Option<Zone>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Guidance {
    name: &'static str,
    count: usize,
    units: &'static str,
    rule: &'static str,
}

impl Guidance {
    fn new(name: &'static str, count: usize, units: &'static str, rule: &'static str) -> Self {
        Self {
            name,
            count,
            units,
            rule,
        }
    }

    fn line(&self) -> String {
        format!(
            "{} · {} {} · {}",
            self.name, self.count, self.units, self.rule
        )
    }

    /// The caller reserves a noninteractive strip; elide rather than cover the
    /// board or adjacent UI at very small widths.
    pub fn draw(&self, strip: Rect) {
        if strip.h < 18. || strip.w < 1. {
            return;
        }
        let line = self.line();
        let size = 14.;
        let budget = strip.w - 16.;
        let line = fit(&line, budget, |s| text_width(s, size));
        if !line.is_empty() {
            draw_rectangle(strip.x, strip.y, strip.w, strip.h, rgb(0x15382f));
            words(
                &line,
                strip.x + 8.,
                strip.y + (strip.h + size * 0.6) / 2.,
                size,
                rgb(0xe4f0e5),
            );
        }
    }
}

fn fit(text: &str, budget: f32, measure: impl Fn(&str) -> f32) -> String {
    if measure(text) <= budget {
        return text.to_owned();
    }
    if measure("…") > budget {
        return String::new();
    }
    let mut result = text.to_owned();
    while result.pop().is_some() {
        let candidate = format!("{}…", result.trim_end());
        if measure(&candidate) <= budget {
            return candidate;
        }
    }
    "…".into()
}

fn klondike(game: &Game, zone: Zone) -> Option<Guidance> {
    // The other Klondike layouts differ in tableau, stock or vacancy rules.
    if !matches!(
        game.layout(),
        KlondikeLayout::Classic | KlondikeLayout::Thoughtful
    ) {
        return None;
    }
    let draw = match game.draw_profile() {
        DrawProfile::One => 1,
        DrawProfile::Three => 3,
    };
    Some(match zone {
        Zone::Stock => Guidance::new(
            "Stock",
            game.stock_len(),
            "remaining",
            if draw == 1 {
                "Draw 1; recycle waste when empty."
            } else {
                "Draw ≤3; recycle waste when empty."
            },
        ),
        Zone::Waste => Guidance::new(
            "Waste",
            game.waste().len().min(draw),
            "shown",
            "Only the top card can move.",
        ),
        Zone::Foundation(suit) => Guidance::new(
            "Foundation",
            game.foundation(suit).len(),
            "cards",
            "Build one suit from ace through king.",
        ),
        Zone::Column(col) if col < Game::COLUMN_COUNT => {
            let cards = game.column(col);
            let visible = cards.iter().filter(|card| card.face_up).count();
            Guidance::new(
                "Tableau",
                visible,
                "face up",
                if cards.is_empty() {
                    "Empty: play a king or king-led run."
                } else {
                    "Build down by alternating colors."
                },
            )
        }
        _ => return None,
    })
}

fn freecell(game: &solgame_app::freecell_game::FreecellGame, zone: Zone) -> Option<Guidance> {
    if game.profile() != freecell::Profile::Classic {
        return None;
    }
    Some(match zone {
        Zone::Cell(index) => Guidance::new(
            "Free cell",
            usize::from(game.cells().get(index)?.is_some()),
            "of 1",
            "Temporarily hold one card.",
        ),
        Zone::Foundation(suit) => Guidance::new(
            "Foundation",
            game.foundation(suit).len(),
            "cards",
            "Build one suit from ace through king.",
        ),
        Zone::Column(index) => {
            let count = game.columns().get(index)?.len();
            Guidance::new(
                "Tableau",
                count,
                "visible",
                if count == 0 {
                    "Empty: any rank may start a column."
                } else {
                    "Build down by alternating colors."
                },
            )
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::Suit;

    fn focus(zone: Zone) -> Context {
        Context {
            hover: None,
            keyboard_focus: Some(zone),
        }
    }

    #[test]
    fn keyboard_focus_provides_context_until_pointer_moves() {
        let mut mode = Modality::default();
        mode.observe(Vec2::ZERO, true);
        mode.observe(Vec2::ZERO, false);
        assert!(mode.keyboard);
        mode.observe(Vec2::ONE, false);
        assert!(!mode.keyboard);
    }

    #[test]
    fn disabled_by_default_and_hover_takes_precedence_over_keyboard_focus() {
        let game = Game::new(42);
        let mut help = PileHelp::default();
        assert!(!help.enabled());
        assert!(help
            .guidance(Board::Klondike(&game), focus(Zone::Stock))
            .is_none());
        help.toggle();
        assert_eq!(
            help.guidance(Board::Klondike(&game), focus(Zone::Stock))
                .unwrap()
                .count,
            game.stock_len()
        );
        let info = help
            .guidance(
                Board::Klondike(&game),
                Context {
                    hover: Some(Zone::Foundation(Suit::Hearts)),
                    keyboard_focus: Some(Zone::Stock),
                },
            )
            .unwrap();
        assert_eq!(info.name, "Foundation");
        help.toggle();
        assert!(help
            .guidance(Board::Klondike(&game), focus(Zone::Stock))
            .is_none());
    }

    #[test]
    fn hidden_cards_and_unrepresented_rules_do_not_leak() {
        let game = Game::new(42);
        let before = game.clone();
        let help = PileHelp { enabled: true };
        let info = help
            .guidance(Board::Klondike(&game), focus(Zone::Column(6)))
            .unwrap();
        assert_eq!(info.count, 1);
        assert!(info.line().contains("1 face up"));
        assert!(!help
            .guidance(Board::Klondike(&game), focus(Zone::Stock))
            .unwrap()
            .line()
            .contains("pass"));
        assert!(help
            .guidance(Board::Klondike(&game), focus(Zone::Cell(0)))
            .is_none());
        assert_eq!(game, before);
    }

    #[test]
    fn freecell_public_counts_and_utf8_narrow_fit() {
        let game = solgame_app::freecell_game::FreecellGame::new(42);
        let before = game.clone();
        let help = PileHelp { enabled: true };
        let info = help
            .guidance(Board::FreeCell(&game), focus(Zone::Cell(0)))
            .unwrap();
        assert_eq!(info.count, 0);
        let measure = |s: &str| s.chars().count() as f32 * 8.;
        let clipped = fit(&info.line(), 80., measure);
        assert!(clipped.ends_with('…') && measure(&clipped) <= 80.);
        assert!(fit(&info.line(), 2., measure).is_empty());
        assert_eq!(game, before);
    }
}
