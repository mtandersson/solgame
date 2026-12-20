//! A short Klondike lesson. A standalone engine has no attempt ID, clock,
//! autosave or history, even if the player is already playing this deal.
use crate::{
    art::{centered, plate, rgb},
    board_render, draw_hint,
    variant::Variant,
    viewport::ModalFrame,
    Appearance, DealMotion,
};
use macroquad::prelude::*;
use solgame_app::{
    board::{self, BoardLayout},
    generic_board::GenericBoard,
    stock_display::StockAmounts,
};
use solgame_core::engine::{assist, registry, Action, Game as _, RuleGame, ZoneRole};

pub fn shortcut() -> bool {
    is_key_pressed(KeyCode::B)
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
}
impl Practice {
    pub fn new() -> Self {
        let game = registry::lookup(&Variant::DrawOne.spec().id)
            .unwrap()
            .start(5)
            .unwrap();
        Self {
            game,
            step: 0,
            playing: false,
            elapsed: 0.,
        }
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
                *self = Self::new();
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
            if let Some(action) = self.hint() {
                self.game.apply(action).expect("legal lesson hint");
                self.step += 1;
            }
            if self.step == LESSON.len() {
                self.playing = false;
            }
        }
    }
    pub fn frame(&mut self, look: Appearance, focused: bool) -> bool {
        let frame = ModalFrame::for_window(vec2(1000., 710.), 710., Vec2::ZERO);
        let mouse = frame.cursor();
        let buttons = [220., 415., 610.].map(|x| Rect::new(x, 645., 170., 44.));
        let pressed = |i: usize, key| {
            focused
                && (is_key_pressed(key)
                    || (is_mouse_button_pressed(MouseButton::Left) && buttons[i].contains(mouse)))
        };
        if !focused {
            self.playing = false;
        }
        self.update(
            pressed(0, KeyCode::Space),
            pressed(1, KeyCode::Right),
            get_frame_time().min(0.1),
        );
        board::set_visible_span(0., 1000.);
        board::set_extra_height(0.);
        frame.paint(|| {
            frame.scrim(rgb(0x103d35));
            let done = self.step == LESSON.len();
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
                    "Stop  [Esc]".into(),
                ])
                .enumerate()
            {
                let disabled = i == 1 && done;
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
                    if disabled { LIGHTGRAY } else { WHITE },
                );
            }
        });
        pressed(2, KeyCode::Escape)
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
                deal_from: Rect::default(),
                deal_order: &|_, _| None,
                deal_total: 0,
                stock_amounts: StockAmounts::for_game(game),
                track: false,
                waste_from_stock: false,
                shown: &|_, n| n,
                spread: &|_, _| None,
                empty: &|_| Some(None),
            },
        );
        if let Some(action) = self.hint() {
            draw_hint(game, Some(layout), None, action);
        }
    }
}

#[test]
fn practice_controls_follow_legal_hints() {
    let mut p = Practice::new();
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
