//! Experimental common card-table painter. A node contains only visible artwork
//! and its destination: hidden cards never carry a rank or suit. The caller
//! supplies layout, paint order, animation transforms, and theme; the backends
//! only cache/composite the resulting straight-alpha sprite.
use crate::{card_art, geometry::Rect};
use solgame_core::Card;

/// The same semantic layers are used by both renderers, not terminal colours or GPU handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Surface {
    Face(Card),
    Back,
    Slot,
    Mark(Mark),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    Focus,
    Selection,
    Hint,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub bounds: Rect,
    pub surface: Surface,
}

impl Node {
    pub fn new(bounds: Rect, surface: Surface) -> Self {
        Self { bounds, surface }
    }
}

/// Runtime-independent styling; the pilot uses the bundled English deck and
/// Royal Blue back only. More artwork sources can be added independently of
/// placement, shadows, outlines and image transport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub background: [u8; 4],
    pub slot: [u8; 4],
    pub paper: [u8; 4],
    pub edge: [u8; 4],
    pub shadow: [u8; 4],
    pub focus: [u8; 4],
    pub selection: [u8; 4],
    pub hint: [u8; 4],
    /// A bundled back index (52–57).
    pub back: usize,
}

pub const PILOT: Theme = Theme {
    background: [33, 76, 65, 255],
    slot: [82, 130, 113, 255],
    paper: [248, 246, 239, 255],
    edge: [210, 206, 194, 255],
    shadow: [4, 17, 15, 110],
    focus: [166, 231, 220, 255],
    selection: [255, 201, 103, 255],
    hint: [192, 242, 138, 255],
    back: 52,
};

/// Explicit process-local opt-in. No preferences are read or written.
pub fn enabled() -> bool {
    #[cfg(target_arch = "wasm32")]
    return false;
    #[cfg(not(target_arch = "wasm32"))]
    {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED
            .get_or_init(|| std::env::var_os("SOLGAME_SHARED_CARD_SCENE").is_some_and(|v| v == "1"))
    }
}

/// Work in sprite-local coordinates so clipping, translation and rotation
/// are presentation concerns. Use one-pixel antialiasing at the actual raster
/// resolution, and keep the shadow inside the card rectangle (including in a
/// Kitty drag image, which must not spill outside its placement).
fn coverage(r: Rect, radius: f32, x: f32, y: f32) -> f32 {
    let (hw, hh) = (r.w / 2., r.h / 2.);
    let radius = radius.min(hw).min(hh).max(0.);
    let dx = (x - (r.x + hw)).abs() - (hw - radius);
    let dy = (y - (r.y + hh)).abs() - (hh - radius);
    let d = dx.max(0.).hypot(dy.max(0.)) + dx.max(dy).min(0.) - radius;
    (0.5 - d).clamp(0., 1.)
}

fn over(dst: &mut [u8; 4], src: [u8; 4], coverage: f32) {
    let sa = f32::from(src[3]) / 255. * coverage;
    let da = f32::from(dst[3]) / 255.;
    let a = sa + da * (1. - sa);
    if a <= 0. {
        return;
    }
    for i in 0..3 {
        dst[i] = ((f32::from(src[i]) * sa + f32::from(dst[i]) * da * (1. - sa)) / a).round() as u8;
    }
    dst[3] = (a * 255.).round() as u8;
}

/// Extend the colour of the nearest visible edge into transparent texels.
/// Alpha remains zero; a GPU's linear filtering or mipmaps cannot blend a
/// black fringe into the antialiased edge. The terminal compositor ignores
/// transparent RGB exactly as before.
fn bleed_edges(image: &mut [u8], width: u32) {
    let pixels = image.as_chunks_mut::<4>().0;
    let mut above = None;
    for row in pixels.chunks_mut(width as usize) {
        let seen = |p: &[u8; 4]| p[3] > 0;
        if let (Some(first), Some(last)) = (row.iter().position(seen), row.iter().rposition(seen)) {
            let [left, right] = [row[first], row[last]].map(|[r, g, b, _]| [r, g, b, 0]);
            row[..first].fill(left);
            row[last + 1..].fill(right);
            above = Some(left);
        } else if let Some(colour) = above {
            row.fill(colour);
        }
    }
    if let Some(first) = pixels.iter().position(|p| p[3] > 0) {
        let [r, g, b, _] = pixels[first];
        pixels[..first].fill([r, g, b, 0]);
    }
}

/// Real shared drawing: artwork, rounded paper, edge, shadow, empty outline,
/// and semantic highlights. Store only this cacheable result in a backend.
/// Alpha remains straight, including antialiased edges and overlays.
pub fn raster(surface: Surface, theme: Theme, width: u32, height: u32) -> Option<Vec<u8>> {
    let pixels = width.checked_mul(height)?;
    if width == 0 || height == 0 || pixels > 2_000_000 {
        return None;
    }
    let (w, h) = (width as f32, height as f32);
    let unit = w.min(h);
    let radius = unit * 0.065;
    let stroke = (unit * 0.018).max(1.);
    let inset = |r: Rect, p: f32| Rect::new(r.x + p, r.y + p, r.w - 2. * p, r.h - 2. * p);
    let bounds = Rect::new(0., 0., w, h);
    let shadow = Rect::new(
        unit * 0.025,
        unit * 0.03,
        (w - unit * 0.025).max(1.),
        (h - unit * 0.03).max(1.),
    );
    let body = Rect::new(
        0.,
        0.,
        (w - unit * 0.025).max(1.),
        (h - unit * 0.045).max(1.),
    );
    let inner = inset(body, stroke.min(unit * 0.1));
    let art_inset = (unit * 0.025).max(1.).round() as u32;
    let art_width = (body.w.floor() as u32).saturating_sub(2 * art_inset).max(1);
    let art_height = (body.h.floor() as u32).saturating_sub(2 * art_inset).max(1);
    let design = match surface {
        Surface::Face(face) => Some(card_art::terminal_index(face)),
        Surface::Back if (52..card_art::ATLAS_DESIGNS).contains(&theme.back) => Some(theme.back),
        Surface::Back => return None,
        _ => None,
    };
    let artwork = match design {
        Some(design) => Some(card_art::raster(design, art_width, art_height)?),
        None => None,
    };
    let mut image = vec![0; pixels as usize * 4];
    for (i, dst) in image.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (ix, iy) = (i as u32 % width, i as u32 / width);
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let cover = |r, rad| coverage(r, rad, x, y);
        match surface {
            Surface::Face(_) | Surface::Back => {
                over(dst, theme.shadow, cover(shadow, radius));
                over(dst, theme.edge, cover(body, radius));
                over(dst, theme.paper, cover(inner, (radius - stroke).max(0.)));
                if let (Some(ax), Some(ay)) = (ix.checked_sub(art_inset), iy.checked_sub(art_inset))
                {
                    if ax < art_width && ay < art_height {
                        let source =
                            artwork.as_ref()?.as_chunks::<4>().0[(ay * art_width + ax) as usize];
                        over(dst, source, cover(body, radius));
                    }
                }
            }
            Surface::Slot | Surface::Mark(_) => {
                let (colour, thickness, dashed) = match surface {
                    Surface::Slot => (theme.slot, stroke, false),
                    Surface::Mark(Mark::Focus) => (theme.focus, stroke * 1.7, true),
                    Surface::Mark(Mark::Selection) => (theme.selection, stroke * 2.2, false),
                    Surface::Mark(Mark::Hint) => (theme.hint, stroke * 2.2, false),
                    _ => unreachable!(),
                };
                let thickness = thickness.min(unit * 0.2);
                let inner = inset(bounds, thickness);
                let edge = (cover(bounds, radius) - cover(inner, (radius - thickness).max(0.)))
                    .clamp(0., 1.);
                // The dashed focus edge is distinct from solid selection/hint edges.
                let along = if x.min(w - x) < y.min(h - y) { y } else { x };
                // Dark beneath, or the pale marks would vanish on a card's paper.
                if thickness > stroke {
                    let under = inset(bounds, (thickness * 1.6).min(unit * 0.3));
                    let dark = cover(bounds, radius) - cover(under, 0.);
                    over(dst, [4, 17, 15, 230], dark.clamp(0., 1.));
                }
                if !dashed || ((along / (thickness * 3.).max(1.)) as u32).is_multiple_of(2) {
                    over(dst, colour, edge);
                }
            }
        }
    }
    // Marks and slots are single-colour layers, so even their hollow centres
    // must keep that RGB behind alpha zero (not black from a new buffer).
    let tint = match surface {
        Surface::Slot => Some(theme.slot),
        Surface::Mark(Mark::Focus) => Some(theme.focus),
        Surface::Mark(Mark::Selection) => Some(theme.selection),
        Surface::Mark(Mark::Hint) => Some(theme.hint),
        _ => None,
    };
    if let Some([r, g, b, _]) = tint {
        for p in image.as_chunks_mut::<4>().0 {
            if p[3] == 0 {
                *p = [r, g, b, 0];
            }
        }
    } else {
        bleed_edges(&mut image, width);
    }
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::{Rank, Suit};

    #[test]
    fn sprite_layers_are_deterministic_transparent_and_themeable() {
        let face = Surface::Face(Card {
            rank: Rank::Ace,
            suit: Suit::Spades,
        });
        let (w, h) = (96, 134);
        let image = raster(face, PILOT, w, h).unwrap();
        assert_eq!(image, raster(face, PILOT, w, h).unwrap());
        let pixels = image.as_chunks::<4>().0;
        assert_eq!(pixels[0][3], 0);
        assert!(
            pixels[0][..3].iter().any(|&v| v != 0),
            "transparent edge must not bleed black"
        );
        assert_eq!(pixels[(w * h / 2 + w / 2) as usize][3], 255);
        assert!(pixels.iter().any(|p| p[3] > 0 && p[3] < 255));
        for surface in [
            Surface::Slot,
            Surface::Mark(Mark::Focus),
            Surface::Mark(Mark::Selection),
            Surface::Mark(Mark::Hint),
        ] {
            let layer = raster(surface, PILOT, w, h).unwrap();
            assert_eq!(layer.as_chunks::<4>().0[(w * h / 2 + w / 2) as usize][3], 0);
            assert!(layer.as_chunks::<4>().0.iter().any(|p| p[3] > 200));
        }
        assert_ne!(
            raster(Surface::Back, PILOT, w, h),
            raster(Surface::Back, Theme { back: 53, ..PILOT }, w, h)
        );
        assert!(raster(face, PILOT, u32::MAX, 2).is_none());
        assert!(raster(face, PILOT, 0, 0).is_none());
    }
}
