//! Translate keyboard and pointer gestures once for every pile-based board.
//! Controllers decide which moves are legal and how to animate them.
use crate::{held::Held, FreeSpot, SpiderSpot, Spot};
use macroquad::prelude::*;

pub const DRAG_DISTANCE: f32 = 7.;

#[derive(Debug, PartialEq, Eq)]
pub enum Navigation {
    Pile(i32),
    Depth(i32),
    Activate,
}

pub fn navigation(pressed: impl Fn(KeyCode) -> bool, shift: bool) -> Option<Navigation> {
    use KeyCode::*;
    if pressed(Enter) || pressed(Space) {
        Some(Navigation::Activate)
    } else if pressed(Tab) || pressed(Left) || pressed(Right) {
        Some(Navigation::Pile(
            if pressed(Left) || pressed(Tab) && shift {
                -1
            } else {
                1
            },
        ))
    } else if pressed(Up) || pressed(Down) {
        Some(Navigation::Depth(if pressed(Up) { -1 } else { 1 }))
    } else {
        None
    }
}

pub trait PileSpot: Copy {
    fn same(self, other: Self) -> bool;
}

impl PileSpot for Spot {
    fn same(self, other: Self) -> bool {
        self.same_pile(other)
    }
}
impl PileSpot for FreeSpot {
    fn same(self, other: Self) -> bool {
        self.0 == other.0
    }
}
impl PileSpot for solgame_app::generic_table::Spot {
    fn same(self, other: Self) -> bool {
        solgame_app::generic_table::GenericTable::same_pile(self, other)
    }
}
impl PileSpot for SpiderSpot {
    fn same(self, other: Self) -> bool {
        self.0 == other.0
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
mod tests {
    use super::*;
    use crate::Zone;
    #[test]
    fn one_navigation_command_per_frame() {
        use KeyCode::*;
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
        check(Spot::Column(0, 1), Spot::Column(0, 2), Spot::Column(1, 0));
        check(
            FreeSpot(Zone::Column(0), 1),
            FreeSpot(Zone::Column(0), 2),
            FreeSpot(Zone::Cell(0), 0),
        );
        check(
            SpiderSpot(Zone::Column(0), 1),
            SpiderSpot(Zone::Column(0), 2),
            SpiderSpot(Zone::Column(1), 0),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardCard {
    Klondike(Spot),
    FreeCell(FreeSpot),
    Shared(crate::GenericSpot),
}

/// A second press is provisional until it ends as a click on the same
/// exposed band. Never launch a transfer while the user may still drag.
#[derive(Default)]
pub struct Clicks {
    previous: Option<(BoardCard, f64, Vec2)>,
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

    pub fn finish(&mut self, card: BoardCard, exact_hit: bool, selected: bool) -> bool {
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
    use BoardCard::Klondike;
    let card = Klondike(Spot::Column(0, 3));
    let neighbor = Klondike(Spot::Column(0, 4));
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
