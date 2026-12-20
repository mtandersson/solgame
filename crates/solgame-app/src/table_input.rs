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
