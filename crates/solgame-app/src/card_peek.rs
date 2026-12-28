//! Inspect only face-up pixels from the current board paint pass. Capturing
//! the actual paint order covers waste fans, free layouts and Pyramid too.
use crate::art::{centered, face_themed, plate, rgb, FaceTheme};
use macroquad::prelude::*;
use solgame_app::dial::{bounds, turn};
use solgame_core::Card;
use std::cell::RefCell;

struct Face {
    card: Card,
    /// Visible parts, turned back by `angle` around the origin of the board.
    visible: Vec<Rect>,
    /// How far the card is turned, in radians. Cards only cover others that
    /// are turned the same way: differently turned piles never overlap.
    angle: f32,
    covered: bool,
}

thread_local! {
    static CAPTURE: RefCell<Option<Vec<Face>>> = const { RefCell::new(None) };
}

/// Later cards can hide any part of an earlier one. A back masks what is
/// under it without ever supplying a card identity.
pub fn painted((rect, angle): (Rect, f32), face: Option<Card>) {
    let center = turn(rect.center(), Vec2::ZERO, -angle);
    let rect = rect.offset(center - rect.center());
    CAPTURE.with_borrow_mut(|slot| {
        let Some(faces) = slot else { return };
        for old in faces.iter_mut().filter(|old| old.angle == angle) {
            if old
                .visible
                .iter()
                .any(|r| r.intersect(rect).is_some_and(|c| c.w > 0. && c.h > 0.))
            {
                old.visible = old.visible.iter().flat_map(|&r| outside(r, rect)).collect();
                old.covered = true;
            }
        }
        if let Some(card) = face {
            faces.push(Face {
                card,
                visible: vec![rect],
                angle,
                covered: false,
            });
        }
    });
}

/// The box around `r`, a part stored turned back by `angle`, where it is drawn.
fn turned_bounds(r: Rect, angle: f32) -> Rect {
    let center = turn(r.center(), Vec2::ZERO, angle);
    bounds(r.offset(center - r.center()), angle)
}

fn outside(r: Rect, cover: Rect) -> Vec<Rect> {
    let Some(c) = r.intersect(cover) else {
        return vec![r];
    };
    [
        Rect::new(r.x, r.y, r.w, c.y - r.y),
        Rect::new(r.x, c.bottom(), r.w, r.bottom() - c.bottom()),
        Rect::new(r.x, c.y, c.x - r.x, c.h),
        Rect::new(c.right(), c.y, r.right() - c.right(), c.h),
    ]
    .into_iter()
    .filter(|part| part.w >= 1. && part.h >= 1.)
    .collect()
}

fn candidates(draw: impl FnOnce()) -> Vec<Face> {
    CAPTURE.set(Some(Vec::new()));
    draw();
    let mut faces = CAPTURE.take().unwrap();
    faces.retain(|f| f.covered && !f.visible.is_empty());
    faces
}

fn at(faces: &[Face], point: Vec2) -> Option<usize> {
    faces.iter().rposition(|face| {
        let point = turn(point, Vec2::ZERO, -face.angle);
        face.visible.iter().any(|r| {
            point.x >= r.x && point.x < r.right() && point.y >= r.y && point.y < r.bottom()
        })
    })
}

pub enum Peek {
    Pointer { point: Vec2, until: f64 },
    Keyboard(usize),
}

fn panel_for(anchor: Vec2, view: Rect) -> Rect {
    let x = if anchor.x < view.center().x {
        anchor.x + 115.
    } else {
        anchor.x - 353.
    };
    let left = view.x + 6.;
    let top = view.y + 6.;
    Rect::new(
        x.clamp(left, (view.right() - 244.).max(left)),
        (anchor.y - 130.).clamp(top, (view.bottom() - 266.).max(top)),
        238.,
        260.,
    )
}

impl Peek {
    pub fn request(mouse: Vec2) -> Option<Self> {
        use KeyCode::*;
        let ctrl = is_key_down(LeftControl) || is_key_down(RightControl);
        if ctrl && is_mouse_button_pressed(MouseButton::Right) {
            Some(Self::Pointer {
                point: mouse,
                until: crate::ui_time::seconds() + 1.2,
            })
        } else if !ctrl && !is_key_down(LeftAlt) && !is_key_down(RightAlt) && is_key_pressed(V) {
            Some(Self::Keyboard(0))
        } else {
            None
        }
    }

    /// The closing event is consumed, never replayed into the board.
    pub fn dismiss(&self) -> bool {
        is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::V)
            || is_mouse_button_pressed(MouseButton::Left)
            || is_mouse_button_pressed(MouseButton::Right)
            || matches!(self,Self::Pointer{until,..} if !is_mouse_button_down(MouseButton::Right)&&crate::ui_time::seconds()>=*until)
    }

    pub fn draw(&mut self, theme: FaceTheme, board: impl FnOnce()) -> bool {
        use KeyCode::*;
        let view = crate::viewport::projected();
        let mut faces = candidates(board);
        faces.retain_mut(|face| {
            if face.angle != 0. {
                // Turned parts are kept whole when any of them is in a zoomed view.
                let angle = face.angle;
                face.visible
                    .retain(|&r| turned_bounds(r, angle).overlaps(&view));
                return !face.visible.is_empty();
            }
            face.visible = face
                .visible
                .iter()
                .filter_map(|r| r.intersect(view))
                .filter(|r| r.w >= 1. && r.h >= 1.)
                .collect();
            !face.visible.is_empty()
        });
        let (index, footer) = match self {
            Self::Pointer { point, .. } => {
                let Some(i) = at(&faces, *point) else {
                    return false;
                };
                (i, "Esc to close".to_string())
            }
            Self::Keyboard(i) => {
                if faces.is_empty() {
                    crate::chrome::message("No partly covered face-up cards.");
                    return false;
                }
                let step = if is_key_pressed(Left) || is_key_pressed(Up) {
                    -1
                } else if is_key_pressed(Right) || is_key_pressed(Down) {
                    1
                } else {
                    0
                };
                *i = (*i as isize + step).rem_euclid(faces.len() as isize) as usize;
                (*i, format!("←  {} / {}  →   Esc", *i + 1, faces.len()))
            }
        };
        let face = &faces[index];
        let anchor = turn(face.visible[0].center(), Vec2::ZERO, face.angle);
        let panel = panel_for(anchor, view);
        let y = panel.y;
        let gold = rgb(0xffdb87);
        for r in &face.visible {
            let center = turn(r.center(), Vec2::ZERO, face.angle);
            let r = r.offset(center - r.center());
            crate::art::turned(r, face.angle, || {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 4., gold)
            });
        }
        plate(panel, 9., gold);
        plate(
            Rect::new(panel.x + 2., y + 2., 234., 256.),
            8.,
            rgb(0x102e31),
        );
        let mid = panel.center().x;
        face_themed(Rect::new(mid - 67., y + 12., 134., 172.), face.card, theme);
        centered(
            &solgame_app::announcer::card_name(face.card),
            mid,
            y + 212.,
            19.,
            WHITE,
        );
        centered(&footer, mid, y + 240., 16., gold);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::{Rank, Suit};
    const ACE: Card = Card {
        rank: Rank::Ace,
        suit: Suit::Hearts,
    };

    #[test]
    fn popup_fits_both_edges_of_a_panned_double_zoom_view() {
        for view in [
            Rect::new(0., 0., 500., 342.5),
            Rect::new(500., 342.5, 500., 342.5),
        ] {
            for point in [
                view.point() + vec2(450., 300.),
                view.point() + vec2(20., 5.),
            ] {
                let panel = panel_for(point, view);
                assert_eq!(view.intersect(panel), Some(panel));
                assert!(!panel.contains(point));
            }
        }
    }

    #[test]
    fn only_a_partly_visible_face_is_inspectable() {
        let faces = candidates(|| {
            painted((Rect::new(0., 0., 80., 100.), 0.), Some(ACE));
            painted((Rect::new(0., 0., 80., 100.), 0.), None);
            painted((Rect::new(0., 20., 80., 100.), 0.), Some(ACE));
            painted((Rect::new(0., 40., 80., 100.), 0.), Some(ACE));
        });
        assert_eq!(faces.len(), 1);
        assert_eq!(at(&faces, vec2(20., 10.)), None);
        assert_eq!(at(&faces, vec2(20., 25.)), Some(0));
        assert_eq!(at(&faces, vec2(20., 40.)), None);
    }

    #[test]
    fn two_neighbors_can_cover_a_card_completely() {
        let faces = candidates(|| {
            painted((Rect::new(0., 0., 80., 100.), 0.), Some(ACE));
            painted((Rect::new(-40., 0., 80., 100.), 0.), None);
            painted((Rect::new(40., 0., 80., 100.), 0.), None);
        });
        assert!(faces.is_empty());
    }

    #[test]
    fn a_turned_card_is_found_on_its_visible_edge_and_kept_when_half_in_view() {
        let angle = std::f32::consts::FRAC_PI_2;
        let card = |x| Rect::new(x, 300., 80., 100.);
        // Three o'clock: the covered card sticks out to the right.
        let faces = candidates(|| {
            painted((card(420.), angle), Some(ACE));
            painted((card(400.), angle), None);
        });
        assert_eq!(at(&faces, vec2(502., 350.)), Some(0));
        assert_eq!(at(&faces, vec2(450., 350.)), None);
        let part = turned_bounds(faces[0].visible[0], angle);
        assert!((part.x - 490.).abs() < 0.01 && (part.w - 20.).abs() < 0.01);
        assert!(part.overlaps(&Rect::new(0., 0., 495., 600.)));
    }
}
