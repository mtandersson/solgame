//! Board coordinates shared by hit testing and the two front ends.
pub use glam::{vec2, Vec2};

#[cfg(feature = "window")]
pub use macroquad::math::Rect;

#[cfg(not(feature = "window"))]
pub use bounds::Rect;

#[cfg(not(feature = "window"))]
mod bounds {
    use super::{vec2, Vec2};

    /// Layout uses closed rectangles: touching edges count as an intersection.
    #[derive(Debug, Default, PartialEq, Clone, Copy)]
    pub struct Rect {
        pub x: f32,
        pub y: f32,
        pub w: f32,
        pub h: f32,
    }

    impl Rect {
        pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
            Self { x, y, w, h }
        }
        pub fn point(self) -> Vec2 {
            vec2(self.x, self.y)
        }
        pub fn size(self) -> Vec2 {
            vec2(self.w, self.h)
        }
        pub fn center(self) -> Vec2 {
            self.point() + self.size() * 0.5
        }
        pub fn left(self) -> f32 {
            self.x
        }
        pub fn top(self) -> f32 {
            self.y
        }
        pub fn right(self) -> f32 {
            self.x + self.w
        }
        pub fn bottom(self) -> f32 {
            self.y + self.h
        }
        pub fn offset(self, delta: Vec2) -> Self {
            Self {
                x: self.x + delta.x,
                y: self.y + delta.y,
                ..self
            }
        }
        pub fn move_to(&mut self, p: Vec2) {
            self.x = p.x;
            self.y = p.y;
        }
        pub fn contains(self, p: Vec2) -> bool {
            (self.x..=self.right()).contains(&p.x) && (self.y..=self.bottom()).contains(&p.y)
        }
        pub fn overlaps(&self, other: &Self) -> bool {
            self.intersect(*other).is_some()
        }
        pub fn intersect(self, other: Self) -> Option<Self> {
            let origin = self.point().max(other.point());
            let end = (self.point() + self.size()).min(other.point() + other.size());
            let size = end - origin;
            (size.x >= 0. && size.y >= 0.).then(|| Self::new(origin.x, origin.y, size.x, size.y))
        }
        pub fn combine_with(self, other: Self) -> Self {
            let origin = self.point().min(other.point());
            let end = (self.point() + self.size()).max(other.point() + other.size());
            let size = end - origin;
            Self::new(origin.x, origin.y, size.x, size.y)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Run in both feature configurations. Hit testing must agree on shared edges.
    #[test]
    fn touching_slots_share_the_edge_but_not_the_next_pixel() {
        let left = Rect::new(-2., 3., 10., 20.);
        let right = left.offset(vec2(10., 5.));
        assert!(left.contains(vec2(8., 8.)));
        assert!(right.contains(vec2(8., 8.)));
        assert!(left.overlaps(&right));
        assert_eq!(left.intersect(right), Some(Rect::new(8., 8., 0., 15.)));
        assert_eq!(left.combine_with(right), Rect::new(-2., 3., 20., 25.));
        assert!(!left.overlaps(&right.offset(vec2(1., 0.))));
    }
}
