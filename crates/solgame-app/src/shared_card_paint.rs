//! Macroquad adapter for the experimental, renderer-neutral card painter.
//! Keep the existing transform stack and animation poses; only upload the
//! common sprite once and let the GPU place/blend it each frame.
use macroquad::prelude::*;
use solgame_app::card_scene::{self, Node, Surface, PILOT};
use std::{cell::RefCell, collections::HashMap, mem::ManuallyDrop};

type Key = (Surface, u16, u16);
thread_local! {
    // Like the illustrated atlas cache, avoid destroying GPU handles after
    // Macroquad has already destroyed its context on thread exit.
    static CACHE: ManuallyDrop<RefCell<HashMap<Key, Texture2D>>> =
        ManuallyDrop::new(RefCell::new(HashMap::new()));
}

pub fn enabled() -> bool {
    card_scene::enabled() && !crate::view_options::current().contrast
}

pub fn color(value: [u8; 4]) -> Color {
    Color::from_rgba(value[0], value[1], value[2], value[3])
}

const GPU_BYTES: usize = 96 * 1024 * 1024;

/// Bucket by physical display pixels, not logical table units. Keep the card
/// aspect and bound allocation during zoom/DPI changes. Small changes reuse a
/// sprite, and the maximum-size whole deck fits the cache with mipmaps.
fn resolution(w: f32, h: f32) -> Option<(u16, u16)> {
    if !(w.is_finite() && h.is_finite() && w > 0. && h > 0.) {
        return None;
    }
    let edge = w.max(h);
    let bucket = [64., 128., 256., 512.]
        .into_iter()
        .find(|&v| edge <= v)
        .unwrap_or(512.);
    let dimension = |v: f32| ((v / edge * bucket / 8.).ceil() * 8.).clamp(8., 512.) as u16;
    Some((dimension(w), dimension(h)))
}

/// RGBA plus the full mipmap pyramid (less than 1/3 additional texels).
fn bytes((_, w, h): Key) -> usize {
    usize::from(w) * usize::from(h) * 4 * 4 / 3 + 16
}

/// The same Node/sprite call used by terminal graphics. Use the existing
/// window projection and the existing safe GL allocation path.
pub fn paint(node: Node) -> bool {
    if !enabled() || node.bounds.w <= 0. || node.bounds.h <= 0. {
        return false;
    }
    let r = node.bounds;
    let physical = crate::render_gl::in_window(r);
    let Some((w, h)) = resolution(physical.w.abs(), physical.h.abs()) else {
        return false;
    };
    let key = (node.surface, w, h);
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if !cache.contains_key(&key) {
            let Some(pixels) = card_scene::raster(node.surface, PILOT, w.into(), h.into()) else {
                return false;
            };
            // Bound GPU residency regardless of zoom and the number of decks.
            let used: usize = cache.keys().copied().map(bytes).sum();
            // Flush Miniquad's texture binding before deletion/name reuse (#861).
            crate::render_gl::prepare_upload();
            if used + bytes(key) > GPU_BYTES {
                cache.clear();
            }
            let texture = Texture2D::from_rgba8(w, h, &pixels);
            texture.set_filter(FilterMode::Linear);
            // Miniquad's WebGL backend cannot mipmap arbitrary NPOT textures.
            // The zoom buckets already keep minification modest.
            #[cfg(not(target_arch = "wasm32"))]
            crate::render_gl::enable_mipmaps(&texture);
            cache.insert(key, texture);
        }
        draw_texture_ex(
            &cache[&key],
            r.x,
            r.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(r.size()),
                ..Default::default()
            },
        );
        true
    })
}

pub fn surface(rect: Rect, surface: Surface) -> bool {
    paint(Node::new(rect, surface))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raster_resolution_tracks_display_density_and_stays_bounded() {
        assert_eq!(resolution(48., 64.), Some((48, 64)));
        assert_eq!(resolution(96., 128.), Some((96, 128)));
        assert_eq!(resolution(192., 256.), Some((192, 256)));
        assert_eq!(resolution(384., 512.), Some((384, 512)));
        assert_eq!(resolution(768., 1024.), Some((384, 512)));
        assert_eq!(resolution(97., 129.), Some((200, 256)));
        assert_eq!(resolution(f32::NAN, 1.), None);
        assert_eq!(resolution(0., 1.), None);
        // 54 visible faces (including two Jokers), a back, a slot, and
        // three highlights at even the largest square size fit together.
        assert!(bytes((Surface::Back, 512, 512)) * 59 < GPU_BYTES);
    }
}
