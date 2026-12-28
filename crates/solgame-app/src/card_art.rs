//! Renderer-independent rasterization of the bundled English-pattern SVG deck.
//! Both the window and optional terminal graphics use exactly these packed originals.
use flate2::read::GzDecoder;
use resvg::{tiny_skia, usvg};
use solgame_core::{Card, Suit};
use std::io::Read as _;

const SOURCES: [&[u8]; 60] = include!(concat!(env!("OUT_DIR"), "/cards.rs"));
/// Number of bundled English faces and illustrated backs.
pub const DESIGNS: usize = SOURCES.len();
/// Face/back designs in the existing desktop atlases, excluding SVG-only Jokers.
pub const ATLAS_DESIGNS: usize = 58;

/// A face, in the order of `SOURCES`.
pub fn english_index(card: Card) -> Option<usize> {
    if card.is_joker() {
        return None;
    }
    let row = match card.suit {
        Suit::Spades => 0,
        Suit::Hearts => 1,
        Suit::Diamonds => 2,
        Suit::Clubs => 3,
    };
    Some(row * 13 + usize::from(card.rank.value() - 1))
}

/// A terminal face including the two original English-pattern Jokers.
pub fn terminal_index(card: Card) -> usize {
    english_index(card).unwrap_or(if card.suit.is_red() { 59 } else { 58 })
}

/// Paint one design into exactly the requested pixel rectangle.
/// Faces are 0–51 (Spades, Hearts, Diamonds, Clubs); backs are 52–57, black/red Jokers 58–59.
pub fn raster(index: usize, width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 {
        return None;
    }
    let mut drawing = Vec::new();
    GzDecoder::new(*SOURCES.get(index)?)
        .read_to_end(&mut drawing)
        .ok()?;
    let tree = usvg::Tree::from_data(
        &drawing,
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )
    .ok()?;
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
        tree.root().abs_stroke_bounding_box()?
    };
    let mut image = tiny_skia::Pixmap::new(width, height)?;
    let sx = width as f32 / bounds.width();
    let sy = height as f32 / bounds.height();
    let transform =
        tiny_skia::Transform::from_row(sx, 0., 0., sy, -bounds.x() * sx, -bounds.y() * sy);
    resvg::render(&tree, transform, &mut image.as_mut());
    // Return straight-alpha RGBA to callers, not the premultiplied tiny-skia pixels.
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
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::Rank;

    #[test]
    fn shared_english_faces_and_backs_have_real_pixels_at_terminal_size() {
        let mut designs = std::collections::BTreeSet::new();
        for suit in Suit::ALL {
            for rank in Rank::ALL {
                let index = english_index(Card { suit, rank }).unwrap();
                let bytes = raster(index, 60, 84).unwrap();
                assert_eq!(bytes.len(), 60 * 84 * 4);
                assert!(
                    bytes
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .any(|p| p[3] > 200 && p[..3].iter().any(|&v| v < 128)),
                    "{suit:?} {rank:?}"
                );
                assert!(designs.insert(bytes), "distinct card images");
            }
        }
        let back = raster(52, 60, 84).unwrap();
        assert!(designs.insert(back));
        assert_eq!(
            english_index(Card {
                suit: Suit::Clubs,
                rank: Rank::Joker
            }),
            None
        );
        for suit in [Suit::Clubs, Suit::Hearts] {
            let joker = raster(
                terminal_index(Card {
                    suit,
                    rank: Rank::Joker,
                }),
                60,
                84,
            )
            .unwrap();
            assert!(joker
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[3] > 200 && p[..3].iter().any(|&v| v < 128)));
            assert!(designs.insert(joker));
        }
        assert!(raster(DESIGNS, 60, 84).is_none());
        assert!(raster(0, 0, 84).is_none());
    }
}
