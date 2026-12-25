//! Classic backs use flat polygons. Six illustrated backs share a texture.
//! The two SVGs use convex polygons and a 100 × 140 viewBox. Decode them
//! once; no source bitmap, texture cache, or DPI-specific resource is needed.
use macroquad::prelude::*;
use std::sync::OnceLock;

use super::{patterns, rgb, BackTheme};

const LATTICE: &str = include_str!("../../assets/backs/lattice.svg");
const BEACON: &str = include_str!("../../assets/backs/beacon.svg");

pub(super) struct Polygon {
    pub(super) color: Color,
    pub(super) points: Vec<Vec2>,
}

fn read_art(svg: &str) -> Vec<Polygon> {
    let mut polygons = Vec::new();
    for line in svg.lines().map(str::trim) {
        let Some(polygon) = line.strip_prefix("<polygon fill=\"#") else {
            // Fixed asset subset by design. A later author should not silently
            // add an SVG feature the renderer does not understand.
            assert!(
                line.is_empty()
                    || line == "</svg>"
                    || line == "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 140\">"
                    || (line.starts_with("<title>") && line.ends_with("</title>"))
                    || (line.starts_with("<!--") && line.ends_with("-->")),
                "unsupported bundled card back element"
            );
            continue;
        };
        let (color, points) = polygon
            .strip_suffix("\"/>")
            .and_then(|line| line.split_once("\" points=\""))
            .expect("bundled card back polygon attributes");
        let color = rgb(u32::from_str_radix(color, 16).expect("bundled card back color"));
        let points: Vec<_> = points
            .split_ascii_whitespace()
            .map(|pair| {
                let (x, y) = pair.split_once(',').expect("bundled card back point");
                vec2(
                    x.parse().expect("bundled card back x"),
                    y.parse().expect("bundled card back y"),
                )
            })
            .collect();
        assert!(points.len() >= 3, "bundled card back needs a polygon");
        polygons.push(Polygon { color, points });
    }
    assert!(!polygons.is_empty(), "bundled card back needs artwork");
    polygons
}

/// The shapes of a back, made the first time it is shown.
fn artwork(theme: BackTheme) -> &'static [Polygon] {
    static ARTWORK: [OnceLock<Vec<Polygon>>; BackTheme::ALL.len()] =
        [const { OnceLock::new() }; BackTheme::ALL.len()];
    ARTWORK[theme.index()].get_or_init(|| match theme {
        BackTheme::Lattice => read_art(LATTICE),
        BackTheme::Beacon => read_art(BEACON),
        // Only if the shared card library cannot draw its own back.
        BackTheme::Crown => read_art(LATTICE),
        _ => patterns::polygons(theme),
    })
}

const COMMONS: &[u8] = include_bytes!("../../assets/backs/commons.png");
const PRINTS: [BackTheme; 6] = [
    BackTheme::RoyalBlue,
    BackTheme::RoyalRed,
    BackTheme::RoyalPurple,
    BackTheme::RoyalGold,
    BackTheme::BlueFrame,
    BackTheme::FourSuits,
];

fn print_area(index: usize) -> Rect {
    Rect::new(2. + 184. * index as f32, 2., 180., 251.)
}

pub(super) fn draw(r: Rect, theme: BackTheme) {
    if let Some(index) = PRINTS.iter().position(|&back| back == theme) {
        if super::svg::draw_back(r, index) {
            return;
        }
        let source = print_area(index);
        // Keep the texture alive through GL shutdown, like the face atlases.
        thread_local! {
            static TEXTURE: std::mem::ManuallyDrop<Texture2D> = std::mem::ManuallyDrop::new(Texture2D::from_file_with_format(COMMONS, None));
        }
        TEXTURE.with(|texture| {
            draw_texture_ex(
                texture,
                r.x,
                r.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(r.size()),
                    source: Some(source),
                    ..Default::default()
                },
            )
        });
        return;
    }
    let polygons = artwork(theme);
    let place = |p: Vec2| vec2(r.x + (p.x / 100.) * r.w, r.y + (p.y / 140.) * r.h);

    // Every solid is convex and can be drawn as a triangle fan. Macroquad
    // batches the triangles and draws them directly at the current scaling.
    for polygon in polygons {
        let anchor = place(polygon.points[0]);
        for edge in polygon.points[1..].windows(2) {
            draw_triangle(anchor, place(edge[0]), place(edge[1]), polygon.color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printed_backs_have_separate_padded_cells() {
        let image = Image::from_file_with_format(COMMONS, None).unwrap();
        assert_eq!(
            (image.width as usize, image.height),
            (184 * PRINTS.len(), 255)
        );
        for (i, theme) in PRINTS.into_iter().enumerate() {
            assert!(BackTheme::ALL.contains(&theme));
            let area = print_area(i);
            assert_eq!(area.x, (i * 184 + 2) as f32);
            assert_eq!(image.get_pixel(i as u32 * 184, 120).a, 0.);
            assert_eq!(image.get_pixel(area.center().x as u32, 120).a, 1.);
        }
    }

    #[test]
    fn backs_use_few_finite_convex_polygons_within_card() {
        for theme in BackTheme::ALL {
            if theme.is_threads() || PRINTS.contains(&theme) {
                continue;
            }
            let polygons = artwork(theme);
            assert!(polygons.len() > 10);
            // A hundred backs may lie on the table at once.
            let triangles: usize = polygons.iter().map(|p| p.points.len() - 2).sum();
            assert!(triangles < 600, "{theme:?}: {triangles}");
            for Polygon { points, .. } in polygons {
                assert!(points
                    .iter()
                    .all(|p| { (0.0..=100.0).contains(&p.x) && (0.0..=140.0).contains(&p.y) }));
                // All other vertices must be on the interior side of each
                // edge. This also rejects self-intersecting polygons.
                for (i, &a) in points.iter().enumerate() {
                    let b = points[(i + 1) % points.len()];
                    assert_ne!(a, b);
                    assert!(points.iter().all(|&p| (b - a).perp_dot(p - a) >= -0.05));
                }
            }
        }
        assert_ne!(LATTICE, BEACON);
    }
}
