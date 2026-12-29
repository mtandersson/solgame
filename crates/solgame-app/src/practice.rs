//! A short Klondike lesson. A standalone engine has no attempt ID, clock,
//! autosave or history, even if the player is already playing this deal.
use crate::toolkit::*;
use crate::{
    art::{centered, face_ink, pip, plate, rank_label, rgb},
    board_render, draw_hint,
    viewport::ModalFrame,
    Appearance, DealMotion,
};
use solgame_app::spec_game::SpecGame;
use solgame_app::{
    board::{self, BoardLayout},
    generic_board::GenericBoard,
    stock_display::StockAmounts,
};
use solgame_core::engine::{assist, Action, CardState, Game as _, RuleGame, ZoneRole};

/// Whether a letter was pressed on its own, as the menus show it.
pub fn shortcut(key: KeyCode) -> bool {
    is_key_pressed(key)
        && ![
            KeyCode::LeftControl,
            KeyCode::RightControl,
            KeyCode::LeftAlt,
            KeyCode::RightAlt,
        ]
        .into_iter()
        .any(is_key_down)
}

// Opening of the pinned seed-5 replay. Resolve destinations through the
// engine so that foundation order and legality stay with the rules.
enum Example {
    Home(usize),
    Build(usize, usize),
    Draw,
    Waste(usize),
}
use Example::*;
const LESSON: &[(Example, &str)] = &[
    (Home(3), "Start a foundation with the ace of hearts."),
    (
        Home(4),
        "Build up by suit. Place the two on the ace of hearts.",
    ),
    (
        Build(1, 5),
        "Build down by alternating colours on the tableau.",
    ),
    (
        Build(7, 5),
        "Move the exposed card to uncover the next card in column 7.",
    ),
    (
        Build(7, 2),
        "Each newly exposed face-down card turns over automatically.",
    ),
    (Draw, "Draw one card from the stock to the waste."),
    (Draw, "Draw again. Only the top waste card is available."),
    (
        Waste(1),
        "Only a king can fill an empty column. Move it from the waste.",
    ),
];

pub struct Practice {
    game: RuleGame,
    step: usize,
    playing: bool,
    elapsed: f32,
    revealing: bool,
}
impl Practice {
    pub fn new() -> Option<Self> {
        let game = SpecGame::DRAW_ONE.entry().start(5).ok()?;
        Some(Self {
            game,
            step: 0,
            playing: false,
            elapsed: 0.,
            revealing: false,
        })
    }
    fn hint(&self) -> Option<Action> {
        let example = &LESSON.get(self.step)?.0;
        let spec = self.game.spec();
        let cols = spec.zones_of(ZoneRole::Tableau);
        assist::hints(&self.game)
            .into_iter()
            .find(|action| match (example, *action) {
                (Draw, Action::Draw) => true,
                (Home(i), Action::Move { from, to, count: 1 }) => {
                    from == cols[i - 1] && spec.zones[to.index()].role == ZoneRole::Foundation
                }
                (Build(i, j), Action::Move { from, to, count: 1 }) => {
                    from == cols[i - 1] && to == cols[j - 1]
                }
                (Waste(j), Action::Move { from, to, count: 1 }) => {
                    spec.zones[from.index()].role == ZoneRole::Waste && to == cols[j - 1]
                }
                _ => false,
            })
    }
    fn update(&mut self, toggle: bool, single: bool, dt: f32) {
        if single {
            self.playing = false;
        } else if toggle {
            if self.step == LESSON.len() {
                match Self::new() {
                    Some(new) => *self = new,
                    None => return,
                }
            }
            self.playing = !self.playing;
            self.elapsed = 0.;
            return;
        } else if self.playing {
            self.elapsed += dt;
        } else {
            return;
        }
        if single || self.elapsed >= 3.5 {
            self.elapsed = 0.;
            if self
                .hint()
                .is_some_and(|hint| self.game.apply(hint).is_ok())
            {
                self.step += 1;
            }
            if self.step == LESSON.len() {
                self.playing = false;
            }
        }
    }
    fn set_reveal(&mut self, visible: bool) {
        self.revealing = visible;
        self.playing = false;
        self.elapsed = 0.;
    }

    // Only the fixed practice deal reaches this view. Read top first without
    // turning any cards in the engine or exposing them to the live hint cache.
    fn rows(&self) -> impl Iterator<Item = (String, &[CardState])> {
        [
            ZoneRole::Tableau,
            ZoneRole::Waste,
            ZoneRole::Foundation,
            ZoneRole::Stock,
        ]
        .into_iter()
        .flat_map(move |role| {
            self.game
                .spec()
                .zones_of(role)
                .into_iter()
                .enumerate()
                .filter_map(move |(i, id)| {
                    let cards = self.game.zone(id);
                    let name = match role {
                        ZoneRole::Tableau => format!("Column {}", i + 1),
                        ZoneRole::Waste => "Waste".into(),
                        ZoneRole::Foundation if cards.is_empty() => return None,
                        ZoneRole::Foundation => "Foundation".into(),
                        ZoneRole::Stock => "Stock".into(),
                        _ => return None,
                    };
                    Some((name, cards))
                })
        })
    }

    fn overview(&self, look: Appearance) {
        centered(
            "Klondike practice   /   Hidden cards revealed",
            500.,
            35.,
            27.,
            rgb(0xffdc92),
        );
        centered(
            "Read each pile from the top, left to right. Gold cards are face down in the lesson.",
            500.,
            66.,
            20.,
            WHITE,
        );
        let mut y = 86.;
        for (name, cards) in self.rows() {
            centered(&name, 94., y + 29., 19., WHITE);
            if cards.is_empty() {
                centered("Empty", 203., y + 29., 17., LIGHTGRAY);
            }
            for (i, c) in cards.iter().rev().enumerate() {
                if i > 0 && i % 12 == 0 {
                    y += 49.;
                }
                let x = 170. + (i % 12) as f32 * 66.;
                let ink = face_ink(c.card.suit, look.visual.face);
                plate(
                    Rect::new(x, y, 60., 41.),
                    6.,
                    if c.face_up { WHITE } else { rgb(0xffdc92) },
                );
                centered(rank_label(c.card.rank as u8), x + 17., y + 28., 22., ink);
                pip(c.card.suit, x + 43., y + 20., 8., ink);
            }
            y += 49.;
        }
    }

    pub fn frame(&mut self, look: Appearance, focused: bool) -> bool {
        let frame = ModalFrame::for_window(vec2(1000., 710.), 710., Vec2::ZERO);
        let mouse = frame.cursor();
        let buttons = [35., 270., 505., 740.].map(|x| Rect::new(x, 645., 225., 44.));
        let pressed = |i: usize, key| {
            focused
                && (is_key_pressed(key)
                    || (is_mouse_button_pressed(MouseButton::Left) && buttons[i].contains(mouse)))
        };
        let back = pressed(3, KeyCode::Escape);
        let close = back && !self.revealing;
        let reveal = pressed(2, KeyCode::R);
        if !focused || back {
            self.set_reveal(false);
        } else if reveal {
            self.set_reveal(!self.revealing);
        } else if !self.revealing {
            self.update(
                pressed(0, KeyCode::Space),
                pressed(1, KeyCode::Right),
                crate::ui_time::delta().min(0.1),
            );
        }
        board::set_visible_span(0., 1000.);
        board::set_extra_height(0.);
        frame.paint(|| {
            frame.scrim(rgb(0x103d35));
            let done = self.step == LESSON.len();
            if self.revealing {
                self.overview(look);
            } else {
                centered("Klondike practice   /   Draw one", 500., 28., 26., WHITE);
                centered(
                "This example teaches the rules. Play may be suboptimal. No scores are recorded.",
                500.,
                55.,
                18.,
                rgb(0xbde3d5),
            );
                self.board(look);
                let line = if done {
                    "Example complete. Stop to return to your game, then press N for a new deal."
                        .to_owned()
                } else {
                    format!(
                        "{} / {}     {}",
                        self.step + 1,
                        LESSON.len(),
                        LESSON[self.step].1
                    )
                };
                centered(&line, 500., 616., 22., WHITE);
            }
            let play = if done {
                "Replay"
            } else if self.playing {
                "Pause"
            } else {
                "Play"
            };
            for (i, (r, label)) in buttons
                .into_iter()
                .zip([
                    format!("{play}  [Space]"),
                    "Step  [Right]".into(),
                    if self.revealing {
                        "Hide cards  [R]"
                    } else {
                        "Reveal cards  [R]"
                    }
                    .into(),
                    if self.revealing {
                        "Back  [Esc]"
                    } else {
                        "Stop  [Esc]"
                    }
                    .into(),
                ])
                .enumerate()
            {
                let disabled = (i == 1 && done) || (self.revealing && i < 2);
                plate(
                    r,
                    9.,
                    if !disabled && r.contains(mouse) {
                        rgb(0x377767)
                    } else {
                        rgb(0x21584b)
                    },
                );
                centered(
                    &label,
                    r.x + r.w / 2.,
                    r.y + 28.,
                    19.,
                    if disabled { rgb(0x9cadab) } else { WHITE },
                );
            }
        });
        close
    }
    fn board(&self, look: Appearance) {
        let game = &self.game;
        let layout = BoardLayout::KLONDIKE;
        let b = GenericBoard::new(game, layout);
        board_render::draw_cards(
            game,
            &b,
            &board_render::Paint {
                locate: None,
                dimmed: &|_, _| false,
                look,
                motion: DealMotion::default(),
                keys: false,
                focus: None,
                selected: None,
                selected_group: &[],
                deal_from: Rect::default(),
                deal_order: &|_, _| None,
                deal_total: 0,
                stock_amounts: StockAmounts::for_game(game),
                track: false,
                shown: &|_, n| n,
                spread: &|_, _| None,
                empty: &|_| Some(None),
            },
        );
        if let Some(action) = self.hint() {
            draw_hint(game, layout, None, action);
        }
    }
}

#[test]
fn practice_controls_follow_legal_hints() {
    let mut p = Practice::new().unwrap();
    p.update(true, false, 0.);
    p.update(false, false, 3.5);
    assert_eq!(p.step, 1);
    p.update(true, false, 0.);
    p.update(false, false, 10.);
    assert_eq!(p.step, 1);
    for i in 1..LESSON.len() {
        assert!(p.hint().is_some(), "missing hint {i}");
        p.update(false, true, 4.);
        assert_eq!(p.step, i + 1);
        assert!(!p.playing);
    }
    p.update(false, true, 0.);
    assert_eq!(p.step, LESSON.len());
    p.update(true, false, 0.);
    assert_eq!(p.step, 0);
    assert!(p.playing);
}

#[test]
fn practice_reveal_is_read_only_and_fits_each_lesson_position() {
    let mut p = Practice::new().unwrap();
    for step in 0..=LESSON.len() {
        assert!(!p.revealing);
        let game = p.game.clone();
        let hint = p.hint();
        p.playing = true;
        p.set_reveal(true);
        assert!(!p.playing);
        assert_eq!(p.rows().map(|(_, cards)| cards.len()).sum::<usize>(), 52);
        assert!(
            p.rows()
                .map(|(_, cards)| cards.len().div_ceil(12).max(1))
                .sum::<usize>()
                <= 11
        );
        assert!(p.rows().any(|(_, cards)| cards.iter().any(|c| !c.face_up)));
        p.set_reveal(false);
        assert_eq!(p.game, game);
        assert_eq!(p.hint(), hint);
        assert_eq!(p.step, step);
        p.update(false, true, 0.);
    }
}
