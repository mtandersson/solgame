use macroquad::prelude::*;
use std::cell::Cell;

thread_local! {
    static VISIBLE: Cell<Rect> = const { Cell::new(Rect { x: 0., y: 0., w: 1000., h: 685. }) };
}

/// The part of board space currently on screen: the board plus any bands the
/// window shows beyond it. Chrome and backgrounds paint across this rect.
pub fn visible() -> Rect {
    VISIBLE.with(Cell::get)
}

thread_local! {
    static PAN:Cell<Vec2>=const{Cell::new(Vec2::ZERO)};
    static DRAG:Cell<Option<Vec2>>=const{Cell::new(None)};
}

/// Pan the magnified camera while keeping the logical pile locations stable.
pub fn scroll() {
    let view = crate::view_options::current();
    if view.zoom == 100 {
        PAN.set(Vec2::ZERO);
        DRAG.set(None);
        return;
    }
    let mouse = Vec2::from(mouse_position());
    if let (Some(last), true) = (
        DRAG.replace(is_mouse_button_down(MouseButton::Middle).then_some(mouse)),
        is_mouse_button_down(MouseButton::Middle),
    ) {
        PAN.set(PAN.get() + (last - mouse) / vec2(screen_width(), screen_height()));
    }
    if is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl) {
        let dir = |key| if is_key_down(key) { 1. } else { 0. };
        let delta = vec2(
            dir(KeyCode::Right) - dir(KeyCode::Left),
            dir(KeyCode::Down) - dir(KeyCode::Up),
        );
        if delta != Vec2::ZERO {
            PAN.set(PAN.get() + delta * get_frame_time() * 1.6);
            macroquad::input::clear_input_queue();
        }
    }
}

/// Letterbox a top-left-origin board onto the default framebuffer.
#[derive(Clone, Copy)]
pub struct Viewport {
    scale: f32,
    full: Vec2,
    offset: Vec2,
}

impl Viewport {
    pub fn new(screen: Vec2, board: Vec2) -> Self {
        Self::with_view(screen, board, crate::view_options::current())
    }
    fn with_view(screen: Vec2, mut board: Vec2, view: crate::view_options::View) -> Self {
        let top = crate::chrome::menu_y(view);
        board.y -= top;
        if !view.status {
            board.y -= crate::H - crate::chrome::STATUS_TOP;
        }
        let scale = (screen.x / board.x).min(screen.y / board.y).max(0.01);
        let full = screen / scale;
        let visible = Rect::new(
            -(full.x - board.x) / 2.,
            top - (full.y - board.y) / 2.,
            full.x,
            full.y,
        );
        VISIBLE.with(|v| v.set(visible));
        solgame_app::board::set_visible_span(visible.x, visible.w);
        let zoom = f32::from(view.zoom) / 100.;
        let full = full / zoom;
        let pan = PAN.get().clamp(Vec2::ZERO, Vec2::splat(zoom - 1.));
        PAN.set(pan);
        Self {
            scale: scale * zoom,
            full,
            offset: -visible.point() - pan * full,
        }
    }

    pub fn camera(self) -> Camera2D {
        Camera2D {
            target: self.full / 2. - self.offset,
            // Camera2D::matrix negates zoom.y for the default framebuffer.
            // Positive zoom therefore puts board y=0 above board y=height.
            zoom: 2. / self.full,
            ..Default::default()
        }
    }

    pub fn pointer(self, screen_position: Vec2) -> Vec2 {
        screen_position / self.scale - self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::camera::Camera;

    // Apply the same clip-to-window mapping used by Macroquad::world_to_screen
    // without requiring a window/context. The camera matrix is Macroquad's.
    fn projected(camera: Camera2D, screen: Vec2, board_point: Vec2) -> Vec2 {
        let clip = camera.matrix().transform_point3(board_point.extend(0.));
        vec2((clip.x + 1.) * screen.x / 2., (1. - clip.y) * screen.y / 2.)
    }

    fn assert_close(actual: Vec2, expected: Vec2) {
        assert!(
            (actual - expected).abs().max_element() < 0.001,
            "{actual:?} != {expected:?}"
        );
    }

    #[test]
    fn double_zoom_reaches_all_corners_and_preserves_input_coordinates() {
        let board = vec2(crate::W, crate::H);
        for screen in [vec2(800., 550.), vec2(1920., 1080.)] {
            let fit = Viewport::new(screen, board);
            for corner in [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE] {
                PAN.set(corner * 2.);
                let zoom = Viewport::with_view(
                    screen,
                    board,
                    crate::view_options::View {
                        zoom: 200,
                        ..Default::default()
                    },
                );
                assert_eq!(zoom.scale, fit.scale * 2.);
                let point = screen * corner;
                assert_close(zoom.pointer(point), fit.pointer(point));
                assert_close(projected(zoom.camera(), screen, zoom.pointer(point)), point);
            }
            Viewport::new(screen, board);
        }
    }

    #[test]
    fn hiding_bars_reclaims_height_and_keeps_pointer_aligned() {
        let screen = vec2(1920., 1080.);
        let board = vec2(crate::W, crate::H);
        let full = Viewport::new(screen, board);
        let compact = Viewport::with_view(
            screen,
            board,
            crate::view_options::View {
                toolbar: false,
                status: false,
                fullscreen: false,
                ..Default::default()
            },
        );
        assert!(compact.scale > full.scale);
        let point = vec2(100., 300.);
        assert_close(
            compact.pointer(projected(compact.camera(), screen, point)),
            point,
        );
        Viewport::new(screen, board);
    }

    #[test]
    fn screen_camera_is_upright_and_pointer_agrees_across_viewports() {
        let board = vec2(1000., 685.);
        for screen in [board, vec2(1280., 720.), vec2(800., 720.), board * 2.] {
            let viewport = Viewport::new(screen, board);
            let scale = (screen.x / board.x).min(screen.y / board.y);
            let gutter = (screen - board * scale) / 2.;
            assert_close(projected(viewport.camera(), screen, Vec2::ZERO), gutter);
            assert_close(projected(viewport.camera(), screen, board), screen - gutter);
            for point in [
                vec2(193., 14.),
                vec2(52., 118.),
                vec2(450., 310.),
                vec2(960., 654.),
            ] {
                let rendered = projected(viewport.camera(), screen, point);
                assert_close(rendered, point * scale + gutter);
                assert_close(viewport.pointer(rendered), point);
            }
        }
    }
}

#[test]
fn klondike_slots_align_with_tableau_across_window_shapes() {
    use solgame_app::board::{BoardLayout, Zone};
    use solgame_core::Suit;
    let board = BoardLayout::KLONDIKE;
    for screen in [vec2(1920., 1080.), vec2(1280., 800.), vec2(800., 550.)] {
        let v = Viewport::new(screen, vec2(crate::W, crate::H));
        let stock = board.slot(Zone::Stock).unwrap();
        let waste = board.slot(Zone::Waste).unwrap();
        let fraction = stock.w * v.scale / screen.x;
        assert!((0.095..=0.118).contains(&fraction));
        let gutter = (waste.x - stock.right()) / stock.w;
        assert!((0.17..=0.49).contains(&gutter));
        for (zone, col) in [(Zone::Stock, 0), (Zone::Waste, 1)].into_iter().chain(
            Suit::ALL
                .into_iter()
                .enumerate()
                .map(|(i, s)| (Zone::Foundation(s), i + 3)),
        ) {
            let slot = board.slot(zone).unwrap();
            let below = board.slot(Zone::Column(col)).unwrap();
            assert_eq!(slot.x, below.x);
            assert!(slot.bottom() < below.y);
            assert!(visible().contains(slot.center()));
        }
    }
    Viewport::new(vec2(crate::W, crate::H), vec2(crate::W, crate::H));
}
