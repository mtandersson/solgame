//! Above the PNG's native size, rasterize the original vectors at display
//! resolution. Keep one high-water mark per card so zooming does not thrash.
use macroquad::prelude::*;
use resvg::{tiny_skia, usvg};
use std::{
    cell::{Cell, RefCell},
    mem::ManuallyDrop,
};

const SOURCES: [&[u8]; 58] = include!(concat!(env!("OUT_DIR"), "/cards.rs"));

struct Entry {
    width: u16,
    tinted: bool,
    texture: Texture2D,
}

thread_local! {
    static START: Cell<Option<f64>> = const { Cell::new(None) };
    static CACHE: ManuallyDrop<RefCell<[Option<Entry>; 58]>> =
        const { ManuallyDrop::new(RefCell::new([const { None }; 58])) };
}

// Spread a cold deck over several frames. Until a card is ready the existing
// atlas can still draw it, including on single-threaded WebAssembly.
pub(crate) fn begin_frame() {
    START.set(None);
}

fn raster(index: usize, width: u16, tinted: bool) -> Option<Image> {
    let tree = usvg::Tree::from_data(SOURCES[index], &usvg::Options::default()).ok()?;
    // Faces occupy fixed cells in the original sheet (without the parent
    // layer translation). The Jack of diamonds has stray geometry outside
    // its cell, so measuring the path bounds would shrink the entire card.
    let bounds = if index < 52 {
        tiny_skia::Rect::from_xywh(
            29. + (index % 13) as f32 * 390.,
            29. + (index / 13) as f32 * 570.,
            362.,
            542.,
        )?
    } else {
        tree.root().abs_stroke_bounding_box()
    };
    let height = (f32::from(width) * 167. / 120.).round() as u16;
    let mut image = tiny_skia::Pixmap::new(width.into(), height.into())?;
    let sx = f32::from(width) / bounds.width();
    let sy = f32::from(height) / bounds.height();
    let transform =
        tiny_skia::Transform::from_row(sx, 0., 0., sy, -bounds.x() * sx, -bounds.y() * sy);
    resvg::render(&tree, transform, &mut image.as_mut());
    // tiny-skia stores premultiplied colours. Macroquad blends straight alpha.
    let mut bytes = image.take();
    for pixel in bytes.as_chunks_mut::<4>().0 {
        let a = pixel[3];
        if a == 0 {
            continue;
        }
        if a < 255 {
            for c in &mut pixel[..3] {
                *c = (u16::from(*c) * 255 / u16::from(a)) as u8;
            }
        }
        if tinted {
            super::illustrated::tint(pixel, index < 39);
        }
    }
    Some(Image {
        bytes,
        width,
        height,
    })
}

fn resolution(index: usize, pixels: f32) -> Option<u16> {
    let native = if index < 52 { 120. } else { 180. };
    // Bound the cache even when a player magnifies the whole board.
    (pixels > native).then(|| ((pixels / 60.).ceil() as u16).min(8) * 60)
}

pub(super) fn draw(r: Rect, index: usize, tinted: bool) -> bool {
    let pixels = r.w * screen_width() * screen_dpi_scale() / crate::viewport::projected().w;
    let Some(width) = resolution(index, pixels) else {
        return false;
    };
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let slot = &mut cache[index];
        if !matches!(slot, Some(e) if e.width >= width && e.tinted == tinted) {
            let now = get_time();
            let start = START.get().unwrap_or(now);
            if now - start > 0.004 {
                return false;
            }
            START.set(Some(start));
            let Some(image) = raster(index, width, tinted) else {
                return false;
            };
            *slot = Some(Entry {
                width,
                tinted,
                texture: Texture2D::from_image(&image),
            });
        }
        draw_texture_ex(
            &slot.as_ref().unwrap().texture,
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_and_zoomed_cards_use_bounded_resolutions() {
        assert_eq!(resolution(0, 120.), None);
        assert_eq!(resolution(52, 180.), None);
        assert_eq!(resolution(51, 241.), Some(300));
        assert_eq!(resolution(57, 2000.), Some(480));
    }
    #[test]
    fn four_colour_ink_survives_zoom() {
        for (i, ink) in [(26, [27, 79, 176]), (39, [20, 105, 46])] {
            let image = raster(i, 240, true).unwrap();
            assert!(image.bytes.as_chunks::<4>().0.iter().any(|p| p[..3] == ink));
        }
    }

    #[test]
    fn zoom_preserves_the_card_in_each_atlas_slot() {
        let pages = [
            include_bytes!("../../assets/cards/english-sh.png").as_slice(),
            include_bytes!("../../assets/cards/english-dc.png").as_slice(),
            include_bytes!("../../assets/backs/commons.png").as_slice(),
        ]
        .map(|data| Image::from_file_with_format(data, None).unwrap());
        for i in 0..SOURCES.len() {
            let (page, column, row, w, h) = if i < 52 {
                (i / 26, i % 13, i / 13 % 2, 120, 167)
            } else {
                (2, i - 52, 0, 180, 251)
            };
            let image = raster(i, 240, false).unwrap();
            assert_eq!(image.get_pixel(120, 167).a, 1., "{i}");
            assert!(image.get_pixel(0, 0).a < 0.1, "{i}");
            let mut error = 0.;
            for y in 0..h {
                for x in 0..w {
                    let a = pages[page].get_pixel(
                        (column * (w + 4) + 2 + x) as u32,
                        (row * (h + 4) + 2 + y) as u32,
                    );
                    let b = image.get_pixel(
                        ((2 * x + 1) * 120 / w) as u32,
                        ((2 * y + 1) * 167 / h) as u32,
                    );
                    error += (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs();
                }
            }
            let mean = error / (w * h * 3) as f32;
            // The two rasterizers anti-alias fine strokes differently.
            assert!(mean < 0.13, "SVG {i} differs from its atlas cell by {mean}");
        }
    }
}
