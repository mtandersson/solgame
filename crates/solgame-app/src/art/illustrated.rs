//! Optional illustrated face textures; the board still owns its hit rectangles.
use macroquad::prelude::*;
use solgame_core::{Card, Suit};
use std::{cell::OnceCell, mem::ManuallyDrop};

const ATLAS: [&[u8]; 2] = [
    include_bytes!("../../assets/cards/illustrated-spades-hearts.png"),
    include_bytes!("../../assets/cards/illustrated-diamonds-clubs.png"),
];

thread_local! {
    // Match the fonts: Miniquad may tear down GL before TLS is dropped.
    static TEXTURES: OnceCell<Option<ManuallyDrop<[Texture2D; 2]>>> = const { OnceCell::new() };
}

fn source(card: Card) -> (usize, Rect) {
    let (page, row) = match card.suit {
        Suit::Spades => (0, 0.),
        Suit::Hearts => (0, 1.),
        Suit::Diamonds => (1, 0.),
        Suit::Clubs => (1, 1.),
    };
    (
        page,
        Rect::new(
            2. + f32::from(card.rank.value() - 1) * 124.,
            2. + row * 171.,
            120.,
            167.,
        ),
    )
}

fn decode(data: &[u8]) -> Option<Image> {
    let image = Image::from_file_with_format(data, None).ok()?;
    ((image.width, image.height) == (1612, 342)).then_some(image)
}

pub(super) fn draw(r: Rect, card: Card) -> bool {
    TEXTURES.with(|cell| {
        let textures = cell.get_or_init(|| {
            let textures = [decode(ATLAS[0])?, decode(ATLAS[1])?].map(|image| {
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Linear);
                texture
            });
            Some(ManuallyDrop::new(textures))
        });
        let Some(textures) = textures else {
            return false;
        };
        let (page, source) = source(card);
        draw_texture_ex(
            &textures[page],
            r.x,
            r.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(r.size()),
                source: Some(source),
                ..Default::default()
            },
        );
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::Rank;

    #[test]
    fn padded_atlases_decode_and_cover_each_card_once() {
        let images = ATLAS.map(|bytes| decode(bytes).unwrap());
        for (page, suit, row) in [
            (0, Suit::Spades, 0),
            (0, Suit::Hearts, 1),
            (1, Suit::Diamonds, 0),
            (1, Suit::Clubs, 1),
        ] {
            let image = &images[page];
            for (col, rank) in Rank::ALL.into_iter().enumerate() {
                let (p, r) = source(Card { suit, rank });
                assert_eq!(
                    (p, r),
                    (
                        page,
                        Rect::new((2 + col * 124) as f32, (2 + row * 171) as f32, 120., 167.)
                    )
                );
                assert_eq!(image.get_pixel(r.x as u32 - 1, r.y as u32 + 40).a, 0.);
                assert_eq!(image.get_pixel(r.x as u32 + 60, r.y as u32 + 80).a, 1.);
            }
        }
        assert!(decode(b"not an atlas").is_none());
    }
}
