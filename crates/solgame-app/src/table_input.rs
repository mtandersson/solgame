//! Translate keyboard and pointer gestures once for every pile-based board.
//! Controllers decide which moves are legal and how to animate them.
use crate::held::Held;
use macroquad::prelude::*;
use solgame_app::generic_table::Spot;

pub const DRAG_DISTANCE: f32 = 7.;

/// Physical button edges retained by the existing input subscriber until
/// the next GUI frame. Miniquad can deliver Down, Motion and Up together;
/// reading only its final mouse position would change the drag's source.
/// One command per frame remains the rule: retain the first down/up pair.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub(super) struct PointerEdges {
    left_down: Option<Vec2>,
    left_up: Option<Vec2>,
    right_down: Option<Vec2>,
    right_up: bool,
    older_left_release: bool,
    older_right_release: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl PointerEdges {
    pub(super) fn down(&mut self, button: MouseButton, at: Vec2) {
        match button {
            MouseButton::Left => {
                self.older_left_release |= self.left_up.is_some() && self.left_down.is_none();
                self.left_down.get_or_insert(at);
            }
            MouseButton::Right => {
                self.older_right_release |= self.right_up && self.right_down.is_none();
                self.right_down.get_or_insert(at);
            }
            _ => {}
        }
    }
    pub(super) fn up(&mut self, button: MouseButton, at: Vec2) {
        match button {
            MouseButton::Left => {
                self.left_up.get_or_insert(at);
            }
            MouseButton::Right => self.right_up = true,
            _ => {}
        }
    }
    /// A release belonging to the previous frame must not be paired with
    /// a subsequent press. Complete the old gesture first, never invent a
    /// source for it from the newer press.
    pub(super) fn left_pressed(&self, reported: bool) -> bool {
        reported && !self.older_left_release
    }
    pub(super) fn right_pressed(&self, reported: bool) -> bool {
        reported && !self.older_right_release
    }
    /// Macroquad divides Miniquad pointer coordinates by the same DPI scale.
    pub(super) fn press_at(&self, cursor: Vec2, dpi: f32, left: bool, right: bool) -> Vec2 {
        left.then_some(self.left_down)
            .flatten()
            .or_else(|| right.then_some(self.right_down).flatten())
            .map_or(cursor, |at| at / dpi.max(f32::EPSILON))
    }
    pub(super) fn left_release_at(&self, cursor: Vec2, dpi: f32, released: bool) -> Vec2 {
        released
            .then_some(self.left_up)
            .flatten()
            .map_or(cursor, |at| at / dpi.max(f32::EPSILON))
    }
}

#[cfg(test)]
use solgame_app::host::{navigation, Navigation};

pub trait PileSpot: Copy {
    fn same(self, other: Self) -> bool;
}

impl PileSpot for Spot {
    fn same(self, other: Self) -> bool {
        solgame_app::generic_table::GenericTable::same_pile(self, other)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Gesture<S> {
    Activate(S),
    Transfer(S, S),
}

pub fn release<S: PileSpot>(
    press: Option<(S, Vec2)>,
    mouse: Vec2,
    held: Option<&Held>,
    mut hit: impl FnMut(Vec2) -> Option<S>,
) -> Option<Gesture<S>> {
    let (source, origin) = press?;
    let target = hit(mouse).or_else(|| held.into_iter().flat_map(Held::probes).find_map(hit))?;
    if source.same(target) {
        Some(Gesture::Activate(source))
    } else if origin.distance(mouse) > DRAG_DISTANCE {
        Some(Gesture::Transfer(source, target))
    } else {
        None
    }
}

#[cfg(test)]
fn spot(zone: u16, index: usize) -> Spot {
    Spot {
        zone: solgame_core::engine::ZoneId(zone),
        index,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_navigation_command_per_frame() {
        use solgame_app::host::PlayKey::*;
        assert_eq!(
            navigation(|key| key == Tab, true),
            Some(Navigation::Pile(-1))
        );
        assert_eq!(
            navigation(|key| key == Right, true),
            Some(Navigation::Pile(1))
        );
        assert_eq!(
            navigation(|key| key == Up, false),
            Some(Navigation::Depth(-1))
        );
        assert_eq!(
            navigation(|key| matches!(key, Space | Down), false),
            Some(Navigation::Activate)
        );
        assert_eq!(navigation(|key| key == Q, false), None);
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn queued_press_motion_release_keeps_original_source_and_target_at_hidpi() {
        let mut edges = PointerEdges::default();
        edges.down(MouseButton::Left, vec2(20., 40.));
        // Motion and release reach the same UI frame, at a different pile.
        edges.up(MouseButton::Left, vec2(220., 40.));
        let cursor = vec2(140., 20.);
        let origin = edges.press_at(cursor, 2., true, false);
        let target = edges.left_release_at(cursor, 2., true);
        assert_eq!(origin, vec2(10., 20.));
        assert_eq!(target, vec2(110., 20.));
        let a = spot(0, 0);
        let b = spot(1, 0);
        assert_eq!(
            release(Some((a, origin)), target, None, |p| (p == target)
                .then_some(b)),
            Some(Gesture::Transfer(a, b))
        );
        // A release of an earlier pressed card does not get redirected to a
        // newer Down that arrived afterwards in the same frame.
        let mut edges = PointerEdges::default();
        edges.up(MouseButton::Left, vec2(220., 40.));
        edges.down(MouseButton::Left, vec2(20., 40.));
        assert!(!edges.left_pressed(true));
        assert_eq!(edges.left_release_at(cursor, 2., true), target);
        let mut edges = PointerEdges::default();
        edges.down(MouseButton::Right, vec2(30., 80.));
        assert_eq!(edges.press_at(cursor, 2., false, true), vec2(15., 40.));
    }

    #[test]
    fn release_preserves_run_origin_and_rejects_jitter() {
        fn check<S: PileSpot + std::fmt::Debug + Eq>(start: S, deeper: S, to: S) {
            let drop = |x, target| {
                release(Some((start, Vec2::ZERO)), vec2(x, 0.), None, |_| {
                    Some(target)
                })
            };
            assert_eq!(drop(10., deeper), Some(Gesture::Activate(start)));
            assert_eq!(drop(5., to), None);
            assert_eq!(drop(10., to), Some(Gesture::Transfer(start, to)));
        }
        check(super::spot(0, 1), super::spot(0, 2), super::spot(1, 0));
    }
}

/// A second press is provisional until it ends as a click on the same
/// exposed band. Never launch a transfer while the user may still drag.
#[derive(Default)]
pub struct Clicks {
    previous: Option<(Spot, f64, Vec2)>,
    moved: Option<(f64, Vec2)>,
    press: Option<(f64, Vec2)>,
}

impl Clicks {
    // A second press can now hit a different card uncovered by the first.
    pub fn is_click(&self) -> bool {
        self.press.is_some()
    }
    pub fn committed(&mut self) {
        let moved = self
            .press
            .or_else(|| self.previous.map(|(_, at, pos)| (at, pos)));
        *self = Self {
            moved,
            ..Self::default()
        };
    }
    pub fn repeats_move(&mut self, now: f64, point: Vec2) -> bool {
        let repeated = self
            .moved
            .take()
            .is_some_and(|(at, pos)| now - at < 0.35 && pos.distance(point) < 8.);
        if repeated {
            self.press = None;
        }
        repeated
    }

    pub fn update(&mut self, now: f64, point: Vec2, pressed: bool, blocked: bool) {
        if blocked
            || !pressed
                && self
                    .press
                    .is_some_and(|(_, origin)| origin.distance(point) > DRAG_DISTANCE)
        {
            *self = Self::default();
        } else if pressed {
            if self.press.is_some() {
                self.previous = None;
            }
            self.press = Some((now, point));
        }
    }

    pub fn finish(&mut self, card: Spot, exact_hit: bool, selected: bool) -> bool {
        let previous = self.previous.take();
        let Some((at, point)) = self.press.take().filter(|_| exact_hit) else {
            return false;
        };
        if selected
            && previous.is_some_and(|(first, time, pos)| {
                first == card && at - time < 0.35 && pos.distance(point) < 8.
            })
        {
            return true;
        }
        self.previous = Some((card, at, point));
        false
    }
}

#[test]
fn double_click_requires_two_completed_clicks_on_the_same_card() {
    let card = spot(0, 3);
    let neighbor = spot(0, 4);
    let p = vec2(50., 50.);
    for (target, delay, blocked, drag, selected, exact, expected) in [
        (card, 0.2, false, false, true, true, true),
        (neighbor, 0.2, false, false, true, true, false),
        (card, 0.4, false, false, true, true, false),
        (card, 0.2, true, false, true, true, false),
        (card, 0.2, false, true, true, true, false),
        (card, 0.2, false, false, false, true, false),
        (card, 0.2, false, false, true, false, false),
    ] {
        let mut clicks = Clicks::default();
        clicks.update(0., p, true, false);
        assert!(!clicks.finish(card, true, false));
        clicks.update(delay, p + Vec2::Y, true, blocked);
        if drag {
            clicks.update(delay, p + Vec2::X * 12., false, false);
        }
        assert_eq!(clicks.finish(target, exact, selected), expected);
    }
}
