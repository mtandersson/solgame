use macroquad::prelude::*;
use solgame_app::host::Projection;
use std::cell::Cell;

thread_local! {
    static VISIBLE: Cell<Rect> = const { Cell::new(Rect { x: 0., y: 0., w: 1000., h: 685. }) };
}

thread_local! {
    static PROJECTED: Cell<Rect> = const { Cell::new(Rect { x: 0., y: 0., w: 1000., h: 685. }) };
}

thread_local! {
    static LIMIT: Cell<f32> = const { Cell::new(f32::INFINITY) };
}

/// A board unit is at most this large on screen at 100% zoom (#818): a Klondike
/// card is then up to 45 mm wide, a little smaller than a real playing card.
const UNIT_MM: f32 = 0.38;

/// Limit the size of cards on a monitor with this many client pixels per mm.
pub fn limit_for(pixels_per_mm: f32) {
    LIMIT.set(UNIT_MM * pixels_per_mm);
}

thread_local! {
    static MODAL: Cell<Option<f32>> = const { Cell::new(None) };
}

/// How many units the window is wide for what is being drawn: the board, or a
/// dialog while `ModalFrame::paint` runs.
pub fn units_across() -> f32 {
    MODAL.get().unwrap_or_else(|| projected().w)
}

/// Currently visible world coordinates after magnification and panning.
pub fn projected() -> Rect {
    PROJECTED.with(Cell::get)
}

/// Unzoomed client bounds in shared logical coordinates. Render and input
/// first lay out this same canvas; optional magnification then pans that canvas.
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
            PAN.set(PAN.get() + delta * crate::ui_time::delta() * 1.6);
            macroquad::input::clear_input_queue();
        }
    }
}

/// Uniform fit with responsive vertical extent, then optional magnification.
#[derive(Clone, Copy)]
pub struct Viewport {
    projection: Projection,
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
        // Zoom first lets the table outgrow the size limit, as far as the window
        // has room, and only magnifies and pans what goes beyond the window.
        let zoom = f32::from(view.zoom) / 100.;
        let full = (screen / board).min_element();
        let normal = full.min(LIMIT.get());
        let wanted = normal * zoom;
        let limit = if solgame_app::board::cards_fill_table() {
            normal
        } else {
            wanted.min(full)
        };
        let zoom = (wanted / limit).max(1.);
        let base = Projection::fit_within(screen, board, top, limit, 1., Vec2::ZERO);
        let visible = base.bounds();
        VISIBLE.set(visible);
        solgame_app::board::set_visible_span(visible.x, visible.w);
        solgame_app::board::set_extra_height((visible.h - board.y).max(0.));
        let pan = PAN.get().clamp(Vec2::ZERO, Vec2::splat(zoom - 1.));
        PAN.set(pan);
        let projection = Projection::fit_within(screen, board, top, limit, zoom, pan);
        PROJECTED.set(projection.bounds());
        Self { projection }
    }

    pub fn camera(self) -> Camera2D {
        Camera2D {
            target: self.projection.bounds().center(),
            // Camera2D::matrix negates zoom.y for the default framebuffer.
            // Positive zoom therefore puts board y=0 above board y=height.
            zoom: 2. / self.projection.extent,
            ..Default::default()
        }
    }

    pub fn pointer(self, screen_position: Vec2) -> Vec2 {
        self.projection.logical(screen_position)
    }
}

/// Independent client projection for a modal with a capped design size.
#[derive(Clone, Copy)]
pub struct ModalFrame {
    scale: f32,
    bounds: Rect,
    pub size: Vec2,
}

impl ModalFrame {
    pub fn new(client: Vec2, preferred: Vec2, min_height: f32) -> Self {
        Self::at(client, preferred, min_height, Vec2::ZERO)
    }

    /// Like `new`, but the modal's own layout keeps its top-left at `origin`
    /// (for panels written in nominal board coordinates).
    pub fn at(client: Vec2, preferred: Vec2, min_height: f32, origin: Vec2) -> Self {
        let client = client.max(Vec2::ONE);
        let margin = (client.min_element() / 30.).min(24.);
        let available = client - Vec2::splat(2. * margin);
        let scale = (available.x / preferred.x)
            .min(available.y / min_height)
            .min(1.);
        let full = client / scale;
        let size = vec2(preferred.x, (available.y / scale).min(preferred.y));
        let corner = (size - full) / 2.;
        Self {
            scale,
            bounds: Rect::new(corner.x + origin.x, corner.y + origin.y, full.x, full.y),
            size,
        }
    }

    /// The frame for the current window, with the pointer taken from it too.
    pub fn for_window(preferred: Vec2, min_height: f32, origin: Vec2) -> Self {
        Self::at(
            vec2(screen_width(), screen_height()),
            preferred,
            min_height,
            origin,
        )
    }

    /// The frame for a dialog that is this panel, in the panel's own coordinates.
    pub fn around(panel: Rect) -> Self {
        Self::for_window(panel.size(), panel.h, panel.point())
    }

    pub fn pointer(self, cursor: Vec2) -> Vec2 {
        self.bounds.point() + cursor / self.scale
    }

    /// Where the pointer is now, in this modal's own coordinates.
    pub fn cursor(self) -> Vec2 {
        self.pointer(Vec2::from(mouse_position()))
    }

    pub fn bounds(self) -> Rect {
        self.bounds
    }

    pub fn scale(self) -> f32 {
        self.scale
    }

    pub fn camera(self) -> Camera2D {
        Camera2D {
            target: self.bounds.center(),
            zoom: 2. / self.bounds.size(),
            ..Default::default()
        }
    }

    /// The same frame for a dialog drawn this much further right and down.
    pub fn moved(mut self, by: Vec2) -> Self {
        self.bounds = self.bounds.offset(by);
        self
    }

    /// Run `draw` in this modal's coordinates, then restore the camera.
    pub fn paint(self, draw: impl FnOnce()) {
        push_camera_state();
        set_camera(&self.camera());
        let outer = MODAL.replace(Some(self.bounds.w));
        draw();
        MODAL.set(outer);
        pop_camera_state();
    }

    /// Dim the table and draw a dialog over it, given where the pointer is.
    pub fn show(self, draw: impl FnOnce(Vec2)) {
        self.paint(|| {
            self.scrim(crate::dialog_style::SCRIM);
            draw(self.cursor());
        });
    }

    /// Dim the whole client, whatever shape the window has.
    pub fn scrim(self, color: Color) {
        let b = self.bounds;
        draw_rectangle(b.x, b.y, b.w, b.h, color);
    }
}

/// Shared regression check for every modal built on `ModalFrame`: at these
/// client sizes (100/150/200% DPI equivalents, extremes and a compact window)
/// the frame's `rect` stays inside the window with its margin, at scale <= 1.
#[cfg(test)]
pub fn assert_modal_fits(make: impl Fn(Vec2) -> ModalFrame, rects: &[Rect]) {
    use macroquad::camera::Camera;
    for client in [
        vec2(1000., 685.),
        vec2(667., 457.),
        vec2(500., 343.),
        vec2(2048., 1430.),
        vec2(3440., 1440.),
        vec2(1720., 720.),
        vec2(720., 1100.),
        vec2(640., 360.),
    ] {
        let frame = make(client);
        assert!(frame.scale() <= 1.0 && frame.scale() > 0.);
        let margin = (client.min_element() / 30.).min(24.);
        let screen = |p: Vec2| {
            let clip = frame.camera().matrix().transform_point3(p.extend(0.));
            vec2((clip.x + 1.) * client.x / 2., (1. - clip.y) * client.y / 2.)
        };
        for rect in rects {
            let tl = screen(rect.point());
            let br = screen(rect.point() + rect.size());
            assert!(
                tl.min_element() >= margin - 0.01 && (client - br).min_element() >= margin - 0.01,
                "{rect:?} leaves the {client:?} window: {tl:?} {br:?}"
            );
            // The pointer maps back to the same local point.
            let back = frame.pointer(tl);
            assert!((back - rect.point()).abs().max_element() < 0.01, "{back:?}");
        }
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

    #[test]
    fn projected_bounds_follow_a_panned_200_percent_board() {
        let board = vec2(1000., 685.);
        let view = crate::view_options::View {
            zoom: 200,
            ..crate::view_options::View::default()
        };
        PAN.set(vec2(0.1, 0.));
        let viewport = Viewport::with_view(board, board, view);
        let clipped = super::projected();
        assert!((clipped.x - 50.).abs() < 0.01);
        assert!(visible().x < clipped.x);
        assert_eq!(viewport.pointer(Vec2::ZERO), clipped.point());
        assert_eq!(
            viewport.pointer(board),
            vec2(clipped.right(), clipped.bottom())
        );
        PAN.set(Vec2::ZERO);
        let _viewport = Viewport::new(board, board);
    }

    #[test]
    fn a_big_screen_gets_more_table_instead_of_larger_cards_until_zoomed() {
        let board = vec2(1000., 685.);
        // A maximised window on a 32-inch 4K monitor.
        let screen = vec2(3840., 2160.);
        let at = |zoom: u16| {
            let view = crate::view_options::View {
                zoom,
                ..Default::default()
            };
            Viewport::with_view(screen, board, view)
        };
        PAN.set(Vec2::ZERO);
        limit_for(5.43);
        let normal = at(100);
        assert!((normal.projection.scale - UNIT_MM * 5.43).abs() < 0.001);
        let table = visible();
        assert!((table.center().x - 500.).abs() < 0.01 && table.w > 1700.);
        assert!(solgame_app::board::extra_height() > 300.);
        assert_eq!(super::projected(), table);
        // There is room for 125% without panning anything out of view.
        let larger = at(125);
        assert!((larger.projection.scale / normal.projection.scale - 1.25).abs() < 0.001);
        assert_eq!(super::projected(), visible());
        let magnified = at(200);
        assert!((magnified.projection.scale / normal.projection.scale - 2.).abs() < 0.001);
        assert!(super::projected().w < visible().w);
        for view in [normal, larger, magnified] {
            let point = vec2(420., 300.);
            let click = projected(view.camera(), screen, point);
            assert!((view.pointer(click) - point).abs().max_element() < 0.01);
        }
        // Pyramid and Clock size their cards by the table, so it stays the same.
        solgame_app::board::set_cards_fill_table(true);
        for zoom in [100, 125, 200] {
            let view = at(zoom);
            assert_eq!(visible(), table);
            let magnified = view.projection.scale / normal.projection.scale;
            assert!((magnified - f32::from(zoom) / 100.).abs() < 0.001);
        }
        solgame_app::board::set_cards_fill_table(false);
        // A window below the limit is laid out as if there were none.
        let small = Viewport::with_view(vec2(1280., 800.), board, Default::default());
        let bounds = visible();
        LIMIT.set(f32::INFINITY);
        let free = Viewport::with_view(vec2(1280., 800.), board, Default::default());
        assert_eq!(small.projection.scale, free.projection.scale);
        assert_eq!(bounds, visible());
    }

    fn assert_close(actual: Vec2, expected: Vec2) {
        assert!(
            (actual - expected).abs().max_element() < 0.001,
            "{actual:?} != {expected:?}"
        );
    }

    #[test]
    fn help_dialog_keeps_margins_and_shared_hitboxes_at_extreme_sizes() {
        for client in [
            vec2(2048., 1430.),
            vec2(3440., 1440.),
            vec2(720., 1100.),
            vec2(640., 360.),
            vec2(1000., 685.),
        ] {
            let frame = crate::HelpFrame::new(client);
            let area = frame.0;
            let surface = area.size;
            let margin = (client.min_element() / 30.).min(24.);
            let top_left = projected(area.camera(), client, Vec2::ZERO);
            let bottom_right = projected(area.camera(), client, surface);
            assert!(top_left.min_element() >= margin - 0.001);
            assert!((client - bottom_right).min_element() >= margin - 0.001);
            assert!(area.scale <= 1.);
            assert!(frame.body().bottom() < frame.close(false).top());
            assert!(frame.close(false).bottom() - 36. < area.size.y);
            for (hitbox, picker) in [
                (frame.close(false), false),
                (frame.close(true), true),
                (crate::ui::help_dialog::HELP_RULES, false),
                (crate::ui::help_dialog::HELP_SHORTCUTS, false),
            ] {
                let click = projected(area.camera(), client, hitbox.center() - vec2(70., 36.));
                assert_close(frame.pointer(click), hitbox.center());
                let (board, modal) = crate::routed_left_presses(true, false, false, 0.);
                assert!(!board && modal);
                if hitbox == frame.close(picker) {
                    assert!(frame.clicked_close(click, modal, picker));
                    assert!(!frame.clicked_close(click, false, picker));
                }
            }
        }
        let base = crate::HelpFrame::new(vec2(1000., 685.));
        let large = crate::HelpFrame::new(vec2(2048., 1430.));
        let compact = crate::HelpFrame::new(vec2(640., 360.));
        assert_eq!(base.0.scale, 1.);
        assert_eq!(large.0.scale, 1.);
        assert_eq!(large.body(), base.body());
        assert!(compact.body().h < base.body().h);
    }

    #[test]
    fn help_uses_logical_client_without_touching_zoomed_board() {
        PAN.set(vec2(0.7, 0.3));
        let client = vec2(2048., 1430.);
        let view = crate::view_options::View {
            toolbar: false,
            zoom: 200,
            ..Default::default()
        };
        let board = Viewport::with_view(client, vec2(crate::W, crate::H), view);
        let old_bounds = visible();
        let pan = PAN.get();
        let physical_clicks = [1., 1.5, 2.].map(|dpi| {
            let frame = crate::HelpFrame::new(client * dpi / dpi);
            let target = frame.close(false).center();
            let pos = projected(frame.0.camera(), client, target - vec2(70., 36.));
            assert_close(frame.pointer(pos * dpi / dpi), target);
            assert!(frame.clicked_close(pos, true, false));
            assert!(!frame.close(false).contains(board.pointer(pos)));
            pos
        });
        assert_close(physical_clicks[0], physical_clicks[1]);
        assert_close(physical_clicks[0], physical_clicks[2]);
        assert_eq!(old_bounds, visible());
        assert_eq!(pan, PAN.get());
        PAN.set(Vec2::ZERO);
    }

    #[test]
    fn hidden_board_toolbar_does_not_mask_an_enlarged_library_press() {
        PAN.set(Vec2::ZERO);
        let display = vec2(3440., 2160.);
        let view = crate::view_options::View {
            toolbar: false,
            zoom: 200,
            ..Default::default()
        };
        let board = Viewport::with_view(display, vec2(crate::W, crate::H), view);
        let library = crate::catalog::Frame::new(display);
        // This is the upper Game Library search line, irrespective of game zoom.
        let click = vec2(425., 130.);
        let own = library.pointer(click);
        let origin = library.pointer(Vec2::ZERO);
        assert!(Rect::new(origin.x + 209., origin.y + 109., 325., 35.).contains(own));
        let board_y = board.pointer(click).y;
        assert!(board_y < crate::chrome::HEADER);
        assert_eq!(
            crate::routed_left_presses(true, false, false, board_y),
            (false, true)
        );
        assert_eq!(
            crate::routed_left_presses(true, true, false, board_y),
            (false, false)
        );
        assert_eq!(
            crate::routed_left_presses(false, false, false, board_y),
            (false, false)
        );
        assert_eq!(
            crate::routed_left_presses(true, false, true, board_y),
            (true, true)
        );
    }

    #[test]
    fn client_edges_anchor_chrome_and_grow_real_card_geometry() {
        use solgame_app::board::{BoardLayout, TableauView};

        struct Dense;
        impl TableauView for Dense {
            fn column_count(&self) -> usize {
                1
            }
            fn face_up(&self, _: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
                std::iter::repeat_n(true, 13)
            }
        }

        let board = vec2(crate::W, crate::H);
        let mut baseline = None;
        for screen in [
            vec2(1280., 720.),
            vec2(960., 980.),
            vec2(720., 1200.),
            vec2(2560., 1080.),
            vec2(640., 360.),
        ] {
            let v = Viewport::new(screen, board);
            let world = visible();
            for point in [world.point(), vec2(world.right(), world.bottom())] {
                assert_close(v.pointer(projected(v.camera(), screen, point)), point);
            }
            assert_close(projected(v.camera(), screen, world.point()), Vec2::ZERO);
            assert_close(
                projected(v.camera(), screen, vec2(world.right(), world.bottom())),
                screen,
            );
            let footer = crate::chrome::status_top();
            assert_close(
                vec2(0., projected(v.camera(), screen, vec2(world.x, footer)).y),
                vec2(0., screen.y - 20. * v.projection.scale),
            );
            let message = crate::chrome::message_top();
            assert!(crate::chrome::stuck_tool(vec2(540., message + 5.)).is_some());
            let pyramid = solgame_app::generic_table::GenericTable::new(
                solgame_core::engine::pyramid::PYRAMID,
                42,
            )
            .unwrap();
            let zones = solgame_app::generic_board::GenericBoard::for_game(&pyramid.game);
            let stock = solgame_app::pyramid_board::stock_rect();
            let waste = solgame_app::pyramid_board::waste_rect();
            let removed = solgame_app::pyramid_board::removed_rect();
            assert!(!stock.overlaps(&waste));
            let hit = |point: Vec2| {
                zones
                    .hit(
                        &pyramid.game,
                        v.pointer(projected(v.camera(), screen, point)),
                    )
                    .map(|hit| hit.zone)
            };
            let spec = pyramid.game.spec();
            assert_eq!(
                hit(stock.center()),
                spec.first_of(solgame_core::engine::ZoneRole::Stock)
            );
            for (_, rect) in solgame_app::pyramid_board::pyramid_rects() {
                assert!(rect.left() >= world.left() && rect.right() <= world.right());
                assert!(rect.top() > crate::chrome::HEADER && rect.bottom() < message);
                assert!(
                    !rect.overlaps(&stock) && !rect.overlaps(&waste) && !rect.overlaps(&removed)
                );
                assert!((rect.w / rect.h - 53. / 70.).abs() < 0.0001);
            }
            // The bottom row is uncovered, so each of its cards takes its own click.
            for zone in &spec.zones_of(solgame_core::engine::ZoneRole::Pyramid)[21..] {
                assert_eq!(hit(zones.slot(*zone).unwrap().center()), Some(*zone));
            }
            let dense_end = [BoardLayout::KLONDIKE, BoardLayout::SPIDER].map(|layout| {
                let last = layout.column(&Dense, 0)[12];
                assert!(last.bottom() < message);
                let p = projected(
                    v.camera(),
                    screen,
                    vec2(last.center().x, last.bottom() - 0.5),
                );
                assert_eq!(layout.hit_tableau(&Dense, v.pointer(p)), Some((0, 12)));
                last.bottom()
            });
            if world.h > board.y + 250. {
                let (width, compact_ends): (f32, [f32; 2]) = baseline.unwrap();
                assert!(stock.w > width * 1.6);
                assert!(dense_end
                    .iter()
                    .zip(compact_ends)
                    .all(|(&end, old)| end > old));
            } else if baseline.is_none() {
                baseline = Some((stock.w, dense_end));
            }
            // Existing fixed modal bounds remain within the fitted logical
            // client; even in a short desktop a close button is reachable.
            let close = crate::appearance_panel::CLOSE.center();
            let p = projected(v.camera(), screen, close);
            assert!(screen.cmpge(p).all() && p.cmpge(Vec2::ZERO).all());
            assert!(crate::appearance_panel::CLOSE.contains(v.pointer(p)));
        }
        Viewport::new(board, board);
    }

    #[test]
    fn client_scrim_covers_tall_wide_and_magnified_viewports() {
        let board = vec2(crate::W, crate::H);
        for screen in [vec2(740., 1100.), vec2(2560., 1080.)] {
            for zoom in [100, 200] {
                for pan in [Vec2::ZERO, Vec2::ONE] {
                    PAN.set(pan);
                    let v = Viewport::with_view(
                        screen,
                        board,
                        crate::view_options::View {
                            zoom,
                            ..Default::default()
                        },
                    );
                    for corner in [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE] {
                        let world = v.pointer(vec2(0.5, 0.5) + corner * (screen - Vec2::ONE));
                        assert!(
                            visible().contains(world),
                            "scrim misses {world:?} at {screen:?}"
                        );
                    }
                }
            }
        }
        Viewport::new(board, board);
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
                assert_eq!(zoom.projection.scale, fit.projection.scale * 2.);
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
        assert!(compact.projection.scale > full.projection.scale);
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
            let gutter = vec2((screen.x - board.x * scale) / 2., 0.);
            assert_close(projected(viewport.camera(), screen, Vec2::ZERO), gutter);
            assert_close(
                projected(viewport.camera(), screen, board),
                gutter + board * scale,
            );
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
        let fraction = stock.w * v.projection.scale / screen.x;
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
