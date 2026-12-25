//! Optional, read-only pile explanations. The UI resolves hover/focus using
//! its existing hit targets; this module neither handles input nor makes moves.
use crate::art::{rgb, text_width, words};
use macroquad::prelude::{draw_rectangle, Rect, Vec2};
use solgame_core::engine::{Course, RuleGame, ZoneId, ZoneRole};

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

pub fn enabled() -> bool {
    SESSION.with(|help| help.borrow().enabled())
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

/// Pile help for a spec-driven patience (#494): the pile under the pointer, or
/// under keyboard focus while the keyboard is in use. Counts only; it never
/// reads a face-down card.
pub fn show_generic(game: &RuleGame, mut hover: Option<ZoneId>, focus: Option<ZoneId>) {
    if focus.is_some() && MODALITY.with(|mode| mode.borrow().keyboard) {
        hover = None;
    }
    draw(|help| {
        help.enabled()
            .then(|| generic(game, hover.or(focus)?))
            .flatten()
    });
}

fn draw(guidance: impl FnOnce(&PileHelp) -> Option<Guidance>) {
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
        if let Some(guidance) = guidance(&help) {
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

pub struct Guidance {
    name: String,
    count: usize,
    units: &'static str,
    rule: String,
}

impl Guidance {
    fn new(name: &str, count: usize, units: &'static str, rule: &str) -> Self {
        Self {
            name: name.to_owned(),
            count,
            units,
            rule: rule.to_owned(),
        }
    }

    fn line(&self) -> String {
        let units = if self.count == 1 && self.units == "cards" {
            "card"
        } else {
            self.units
        };
        format!("{} · {} {} · {}", self.name, self.count, units, self.rule)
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

/// FreeCell says what its rules add to the shared sentences.
fn freecell(role: ZoneRole, count: usize) -> Option<Guidance> {
    Some(match role {
        ZoneRole::Cell => Guidance::new("Free cell", count, "of 1", "Temporarily hold one card."),
        ZoneRole::Foundation => Guidance::new(
            "Foundation",
            count,
            "cards",
            "Build one suit from ace through king.",
        ),
        ZoneRole::Tableau => Guidance::new(
            "Tableau",
            count,
            "visible",
            if count == 0 {
                "Empty: any rank may start a column."
            } else {
                "Build down by alternating colors."
            },
        ),
        _ => return None,
    })
}

/// Games in which rows of cards count as hands.
fn hands(role: ZoneRole, count: usize) -> Option<Guidance> {
    let (name, units, rule) = match role {
        ZoneRole::Stock => ("Stock", "remaining", "Cards are dealt from here."),
        ZoneRole::Waste => ("Open card", "cards", "The next card, or the starter."),
        ZoneRole::Tableau => ("Hand", "cards", "This place holds one card."),
        ZoneRole::Cell => ("Crib", "cards", "Two of your cards go here."),
        ZoneRole::Discard => ("Discard", "cards", "Earlier rounds rest here."),
        _ => return None,
    };
    Some(Guidance::new(name, count, units, rule))
}

/// What every spec-driven patience can honestly say about a pile: its role,
/// how many cards it holds and what that role is for, from the spec alone.
fn generic(game: &RuleGame, zone: ZoneId) -> Option<Guidance> {
    let spec = game.spec().zones.get(zone.index())?;
    let cards = game.zone(zone);
    let count = cards.len();
    let face_up = cards.iter().filter(|card| card.face_up).count();
    let id = game.spec().id.as_str();
    if id == solgame_core::engine::freecell::FREECELL {
        return freecell(spec.role, count);
    }
    if [
        solgame_core::engine::klondike::KLONDIKE_DRAW1,
        solgame_core::engine::klondike::KLONDIKE_DRAW3,
        solgame_core::engine::klondike::VEGAS_DRAW1,
        solgame_core::engine::klondike::VEGAS_DRAW3,
        "thoughtful",
    ]
    .contains(&id)
    {
        return klondike(game, spec.role, zone);
    }
    if game.spec().hands.is_some() {
        return hands(spec.role, count);
    }
    // Only what holds for every patience: no build rule, redeal or pass count.
    let (name, units, count, mut rule) = match spec.role {
        ZoneRole::Stock => (
            "Stock",
            "remaining",
            count,
            if count == 0 {
                "No cards left.".to_owned()
            } else {
                "Cards are drawn from here.".to_owned()
            },
        ),
        ZoneRole::Waste => (
            "Waste",
            "cards",
            count,
            if count == 0 {
                "Empty.".to_owned()
            } else {
                "The top card can be played.".to_owned()
            },
        ),
        ZoneRole::Foundation => (
            "Foundation",
            "cards",
            count,
            match spec.fixed_suit {
                _ if spec.runs_only => "Finished runs from King to Ace go here.".to_owned(),
                Some(suit) => format!("Collects {} only.", format!("{suit:?}").to_lowercase()),
                None => "Cards are collected here.".to_owned(),
            },
        ),
        ZoneRole::Tableau => (
            "Tableau",
            "face up",
            face_up,
            if count == 0 {
                "Empty pile.".to_owned()
            } else {
                "The top card can be played.".to_owned()
            },
        ),
        ZoneRole::Reserve => (
            "Reserve",
            "cards",
            count,
            if count == 0 {
                "Empty.".to_owned()
            } else if let Some((_, cards)) = spec.sleeps_until.filter(|_| face_up == 0) {
                let done = if cards == 1 { "started" } else { "filled" };
                format!("Opens once the foundation with the same number has been {done}.")
            } else {
                "The top card can be played.".to_owned()
            },
        ),
        ZoneRole::Cell if spec.opens_after.is_some() => (
            "Pocket",
            "cards",
            count,
            if !game.is_open(zone) {
                "Opens when the stock has run out."
            } else if spec.capacity.is_some() {
                "Takes one card at a time. The top card can be played."
            } else if count == 0 {
                "Holds one card or one run."
            } else {
                "Its cards leave together."
            }
            .to_owned(),
        ),
        ZoneRole::Cell => (
            "Cell",
            "cards",
            count,
            match spec.capacity {
                _ if !game.is_open(zone) => "This cell is gone.".to_owned(),
                Some(1) if spec.vanishes => {
                    "Holds one card, and is gone when that has left.".to_owned()
                }
                Some(1) => "Holds one card.".to_owned(),
                Some(limit) => format!("Holds up to {limit} cards."),
                None => "Holds cards temporarily.".to_owned(),
            },
        ),
        ZoneRole::Discard if game.spec().jokers > 0 => (
            "Jokers",
            "set aside",
            count,
            "Open jokers can rest here. They do not come back.".to_owned(),
        ),
        ZoneRole::Discard if game.spec().course == Some(Course::SetsAside) => (
            "Set aside",
            "cards",
            count,
            "These cards come back when the stock is empty.".to_owned(),
        ),
        ZoneRole::Discard => (
            "Discard",
            "cards",
            count,
            "Played cards rest here.".to_owned(),
        ),
        ZoneRole::Pyramid => (
            "Pyramid",
            "cards",
            count,
            if count == 0 {
                "Empty.".to_owned()
            } else {
                "Only uncovered cards can be played.".to_owned()
            },
        ),
    };
    if let Some(rank) = game.called_rank().filter(|_| spec.role == ZoneRole::Waste) {
        rule = format!("{} is called.", solgame_app::announcer::rank_name(rank));
    }
    // Say "covered" only while a covering pile still has cards.
    if game.is_covered(zone) && !(spec.role == ZoneRole::Cell && count == 0) {
        let cover = spec.blocked_by.first();
        let cover = cover.map(|cover| game.spec().zones[cover.index()].role);
        rule = if spec.leaves_after.is_some() {
            "Leaves when all other cards are home."
        } else if spec.role == ZoneRole::Cell && cover == Some(ZoneRole::Waste) {
            "Locked until the turned card is played."
        } else if spec.role == ZoneRole::Foundation {
            "Cards can go back when the stock has run out."
        } else if spec.freed_by_any && spec.blocked_by.len() > 1 {
            "Locked until one of the side piles is empty."
        } else if spec.role == ZoneRole::Cell {
            "Locked until its side pile is empty."
        } else if cover == Some(ZoneRole::Cell) {
            "Locked while the cell above it holds a card."
        } else {
            "Covered by other cards."
        }
        .to_owned();
    }
    Some(Guidance::new(name, count, units, &rule))
}

/// Klondike and Thoughtful add their build rule and draw count. The other
/// layouts of the family differ in tableau, stock or vacancy rules.
fn klondike(game: &RuleGame, role: ZoneRole, zone: ZoneId) -> Option<Guidance> {
    let cards = game.zone(zone);
    let count = cards.len();
    let draw = game.spec().stock.map_or(1, |stock| stock.draw);
    Some(match role {
        ZoneRole::Stock => Guidance::new(
            "Stock",
            count,
            "remaining",
            if draw == 1 {
                "Draw 1; recycle waste when empty."
            } else {
                "Draw ≤3; recycle waste when empty."
            },
        ),
        ZoneRole::Waste => Guidance::new(
            "Waste",
            count.min(usize::from(draw)),
            "shown",
            "Only the top card can move.",
        ),
        ZoneRole::Foundation => Guidance::new(
            "Foundation",
            count,
            "cards",
            "Build one suit from ace through king.",
        ),
        ZoneRole::Tableau => Guidance::new(
            "Tableau",
            cards.iter().filter(|card| card.face_up).count(),
            "face up",
            if count == 0 {
                "Empty: play a king or king-led run."
            } else {
                "Build down by alternating colors."
            },
        ),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::{Action, Game as _};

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
    fn hidden_cards_and_unrepresented_rules_do_not_leak() {
        let game = solgame_core::engine::registry::lookup_str("klondike-draw1")
            .and_then(|entry| entry.start(42).ok())
            .expect("Klondike deals");
        let before = game.clone();
        assert!(!PileHelp::default().enabled());
        let columns = game.spec().zones_of(ZoneRole::Tableau);
        let info = generic(&game, columns[6]).unwrap();
        assert_eq!(info.count, 1);
        assert!(info.line().contains("1 face up"));
        let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
        assert!(!generic(&game, stock).unwrap().line().contains("pass"));
        assert_eq!(game, before);
    }

    #[test]
    fn every_pile_of_every_spec_patience_has_honest_help() {
        for entry in solgame_core::engine::registry::entries() {
            let game = entry.start(7).expect("registry deals every game");
            let before = game.clone();
            for index in 0..game.spec().zones.len() {
                let zone = ZoneId(index as u16);
                let info = generic(&game, zone).expect("every zone is explained");
                let cards = game.zone(zone);
                assert!(
                    info.count <= cards.len(),
                    "{}: {}",
                    entry.id().as_str(),
                    info.line()
                );
                if game.spec().zones[index].role == ZoneRole::Tableau {
                    // Only the face-up cards are counted, never face-down ones.
                    assert_eq!(info.count, cards.iter().filter(|c| c.face_up).count());
                }
                assert!(!info.line().is_empty());
            }
            assert!(generic(&game, ZoneId(u16::MAX)).is_none());
            assert_eq!(game, before);
        }
    }

    #[test]
    fn a_locked_cell_says_what_it_waits_for() {
        for (id, words) in [
            ("napoleon", "its side pile"),
            ("master", "one of the side piles"),
        ] {
            let mut game = solgame_core::engine::registry::lookup_str(id)
                .unwrap()
                .start(3)
                .unwrap();
            for cell in game.spec().zones_of(ZoneRole::Cell) {
                let from = game.spec().zones_of(ZoneRole::Tableau)[0];
                let help = |game: &RuleGame| generic(game, cell).unwrap().line();
                assert!(!help(&game).contains("Locked"));
                let (count, to) = (1, cell);
                game.apply(Action::Move { from, count, to }).unwrap();
                assert!(help(&game).contains(words), "{}", help(&game));
            }
        }
    }

    #[test]
    fn freecell_public_counts_and_utf8_narrow_fit() {
        let entry =
            solgame_core::engine::registry::lookup_str("freecell").expect("FreeCell is registered");
        let game = entry.start(42).expect("FreeCell deals");
        let cell = game.spec().zones_of(ZoneRole::Cell)[0];
        let info = generic(&game, cell).unwrap();
        assert_eq!((info.name.as_str(), info.count), ("Free cell", 0));
        assert_eq!(info.units, "of 1");
        let measure = |s: &str| s.chars().count() as f32 * 8.;
        let clipped = fit(&info.line(), 80., measure);
        assert!(clipped.ends_with('…') && measure(&clipped) <= 80.);
        assert!(fit(&info.line(), 2., measure).is_empty());
    }
}
