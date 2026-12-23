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
