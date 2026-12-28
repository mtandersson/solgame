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

/// The same Node/sprite call used by terminal graphics. Quantize raster
/// dimensions by two pixels to avoid rerasterizing for tiny layout changes.
pub fn paint(node: Node) -> bool {
    if !enabled() || node.bounds.w <= 0. || node.bounds.h <= 0. {
        return false;
    }
    let dimension = |v: f32| ((v / 2.).ceil() * 2.).clamp(2., 256.) as u16;
    let r = node.bounds;
    let (w, h) = (dimension(r.w), dimension(r.h));
    let key = (node.surface, w, h);
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if !cache.contains_key(&key) {
            let Some(pixels) = card_scene::raster(node.surface, PILOT, w.into(), h.into()) else {
                return false;
            };
            // Bound GPU residency regardless of zoom and the number of decks.
            let bytes = |(_, w, h): Key| usize::from(w) * usize::from(h) * 4;
            let used: usize = cache.keys().copied().map(bytes).sum();
            if used + bytes(key) > 32 * 1024 * 1024 {
                cache.clear();
            }
            let texture = Texture2D::from_rgba8(w, h, &pixels);
            texture.set_filter(FilterMode::Linear);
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
