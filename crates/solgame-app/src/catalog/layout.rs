//! Game Library coordinates. This camera never changes the table's geometry.
use macroquad::prelude::{vec2, Camera2D, Rect, Vec2};

pub const SIZE: Vec2 = vec2(1000., 685.);

#[derive(Clone, Copy)]
pub struct Frame {
    scale: f32,
    bounds: Rect,
    pub(super) layout: Layout,
}

impl Frame {
    /// Macroquad already supplies logical window sizes and mouse positions.
    /// Backing DPI is used by the renderer, not as another layout scale.
    pub fn new(client: Vec2) -> Self {
        let client = client.max(Vec2::ONE);
        let scale = (client.x / SIZE.x).min(client.y / SIZE.y).min(1.);
        let full = client / scale;
        let origin = (SIZE - full) / 2.;
        let compact = client.x < 820. || client.y < 540.;
        // Grow the centered picker, not the board. Extra monitor space is
        // backdrop rather than more rows of small game tiles.
        let max_extra = if compact {
            vec2(220., 250.)
        } else {
            vec2(620., 380.)
        };
        Self {
            scale,
            bounds: Rect::new(origin.x, origin.y, full.x, full.y),
            layout: Layout {
                compact,
                extra: (full - SIZE).clamp(Vec2::ZERO, max_extra),
            },
        }
    }

    pub fn pointer(self, cursor: Vec2) -> Vec2 {
        self.bounds.point() + cursor / self.scale
    }

    pub(super) fn client(self) -> Vec2 {
        self.bounds.size() * self.scale
    }

    pub(super) fn camera(self) -> Camera2D {
        Camera2D {
            target: self.bounds.center(),
            zoom: 2. / self.bounds.size(),
            ..Default::default()
        }
    }

    pub(super) fn bounds(self) -> Rect {
        self.bounds
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
pub(super) struct Layout {
    pub compact: bool,
    pub extra: Vec2,
}

impl Layout {
    pub(super) fn upper_left(self) -> Vec2 {
        -self.extra / 2.
    }

    pub(super) fn lower_left(self) -> Vec2 {
        vec2(-self.extra.x / 2., self.extra.y / 2.)
    }

    pub(super) fn upper_right(self) -> Vec2 {
        -self.lower_left()
    }

    pub(super) fn lower_right(self) -> Vec2 {
        self.extra / 2.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::camera::Camera;

    fn project(frame: Frame, size: Vec2, world: Vec2) -> Vec2 {
        let clip = frame.camera().matrix().transform_point3(world.extend(0.));
        vec2((clip.x + 1.) * size.x / 2., (1. - clip.y) * size.y / 2.)
    }

    #[test]
    fn library_camera_caps_fit_without_changing_the_board() {
        let board = crate::Viewport::new(vec2(1600., 900.), SIZE);
        let before = crate::viewport::visible();
        let pointer = board.pointer(vec2(800., 500.));
        let baseline = Frame::new(SIZE);
        let medium = Frame::new(vec2(1280., 800.));
        let large = Frame::new(vec2(1600., 1000.));
        assert_eq!((baseline.scale, medium.scale, large.scale), (1., 1., 1.));
        assert_eq!(baseline.layout.capacity(), 9);
        assert!(medium.layout.capacity() > baseline.layout.capacity());
        assert!(large.layout.capacity() > medium.layout.capacity());

        for size in [
            vec2(640., 360.),
            vec2(720., 1100.),
            vec2(2390., 510.),
            vec2(1600., 1000.),
        ] {
            let frame = Frame::new(size);
            for point in [
                frame.bounds.point(),
                frame.bounds.center(),
                frame.layout.row(0).center(),
            ] {
                assert!(
                    (frame.pointer(project(frame, size, point)) - point)
                        .abs()
                        .max_element()
                        < 0.001
                );
            }
            assert!(frame.scale <= 1.);
        }
        assert_eq!(crate::viewport::visible(), before);
        assert_eq!(board.pointer(vec2(800., 500.)), pointer);
    }

    #[test]
    fn equal_logical_clients_at_standard_fractional_and_high_dpi_match() {
        // Macroquad hands both input and dimensions through in logical units.
        let logical_size = vec2(1280., 800.);
        let logical_cursor = vec2(410., 275.);
        let baseline = Frame::new(logical_size);
        for dpi in [1., 1.5, 2.] {
            let framebuffer = logical_size * dpi;
            let backing_pointer = logical_cursor * dpi;
            let frame = Frame::new(framebuffer / dpi);
            assert!(frame.layout == baseline.layout);
            assert_eq!(
                frame.pointer(backing_pointer / dpi),
                baseline.pointer(logical_cursor)
            );
        }
    }
}
