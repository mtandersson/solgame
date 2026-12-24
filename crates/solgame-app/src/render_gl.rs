//! Low-level Macroquad operations for the active render thread. Never return
//! internal GL references or keep them across calls into drawing code.
use macroquad::prelude::*;

#[expect(unsafe_code)]
pub(super) fn prepare_upload() {
    // Bind the white texture before replacing a texture. Miniquad can still
    // consider a deleted texture bound if the driver reuses its name (#861).
    draw_rectangle(0., 0., 1., 1., Color::new(0., 0., 0., 0.));
    // SAFETY: the live frame owns the GL context and no other borrow survives
    // the draw above. The temporary is used only for the synchronous flush.
    unsafe { get_internal_gl() }.flush();
}

#[expect(unsafe_code)]
pub(super) fn transformed(matrix: Mat4, draw: impl FnOnce()) {
    crate::art::see_turn(&matrix);
    // SAFETY: on the render thread, release the exclusive context reference
    // at the end of the statement, before draw can re-enter Macroquad.
    unsafe { get_internal_gl() }
        .quad_gl
        .push_model_matrix(matrix);
    draw();
    // SAFETY: drawing has returned on the same thread. Acquire a fresh
    // temporary context reference to pop the matching matrix.
    unsafe { get_internal_gl() }.quad_gl.pop_model_matrix();
}

#[expect(unsafe_code)]
pub(super) fn enable_mipmaps(texture: &Texture2D) {
    let id = texture.raw_miniquad_id();
    // SAFETY: the caller holds a live texture from the current frame. No
    // Macroquad calls or callbacks overlap this exclusive backend borrow.
    let gl = unsafe { get_internal_gl() }.quad_context;
    gl.texture_generate_mipmaps(id);
    gl.texture_set_min_filter(
        id,
        miniquad::FilterMode::Linear,
        miniquad::MipmapFilterMode::Linear,
    );
}

/// How the current camera shows the table or a dialog in the window.
#[cfg(any(target_os = "linux", target_arch = "wasm32"))]
pub(super) struct View {
    /// Pixels on the screen for each unit.
    pub scale: f32,
    projection: Mat4,
    screen: Vec2,
}

/// `None` when nothing can be seen.
#[cfg(any(target_os = "linux", target_arch = "wasm32"))]
#[expect(unsafe_code)]
pub(super) fn view() -> Option<View> {
    // SAFETY: the temporary only reads the matrix, on the render thread, and is
    // gone at the end of the statement.
    let projection = unsafe { get_internal_gl() }.quad_gl.get_projection_matrix();
    let screen = vec2(screen_width(), screen_height()) * miniquad::window::dpi_scale();
    let scale = projection.x_axis.x * screen.x / 2.;
    (scale > 0.).then_some(View {
        scale,
        projection,
        screen,
    })
}

#[cfg(any(target_os = "linux", target_arch = "wasm32"))]
impl View {
    /// The point closest to `point` that is a whole pixel on the screen.
    pub fn on_a_pixel(&self, point: Vec2) -> Vec2 {
        let half = self.screen / 2.;
        let shown = self.projection.project_point3(point.extend(0.)).truncate() * half;
        // Pixels are counted from a corner, not from the middle.
        let whole = (shown + half).round() - half;
        let back = self.projection.inverse();
        back.project_point3((whole / half).extend(0.)).truncate()
    }
}
