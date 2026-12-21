//! Optional illustrated face textures; the board still owns its hit rectangles.
use super::FaceTheme;
use macroquad::prelude::*;
use solgame_core::{Card, Suit};
use std::{cell::RefCell, mem::ManuallyDrop};

struct Deck {
    pages: [&'static [u8]; 2],
    area: Rect,
    filter: FilterMode,
}

macro_rules! deck {
    ($left:literal, $right:literal) => {
        Deck {
            pages: [
                include_bytes!(concat!("../../assets/cards/", $left)),
                include_bytes!(concat!("../../assets/cards/", $right)),
            ],
            area: Rect::new(2., 2., 120., 167.),
            filter: FilterMode::Linear,
        }
    };
}

fn deck(theme: FaceTheme) -> Option<Deck> {
    Some(match theme {
        FaceTheme::Illustrated => Deck {
            // The accessibility/alternate-board path reuses the same encoded pages as the GPU pilot.
            pages: card_table::assets::illustrated_faces()
                .small
                .pngs
                .try_into()
                .expect("two illustrated pages"),
            area: Rect::new(2., 2., 120., 167.),
            filter: FilterMode::Linear,
        },
        FaceTheme::Woodcut => deck!("woodcut-spades-hearts.png", "woodcut-diamonds-clubs.png"),
        FaceTheme::Ornamental => deck!(
            "ornamental-spades-hearts.png",
            "ornamental-diamonds-clubs.png"
        ),
        FaceTheme::Cartoon => deck!("cartoon-spades-hearts.png", "cartoon-diamonds-clubs.png"),
        FaceTheme::RetroPixel => Deck {
            area: Rect::new(6., 5., 112., 160.),
            filter: FilterMode::Nearest,
            ..deck!("pixel-sh.png", "pixel-dc.png")
        },
        _ => return None,
    })
}

type Slot = Option<((FaceTheme, bool), Option<[Texture2D; 2]>)>;
thread_local! {
    // At most the in-play and the preview deck are resident. Like fonts,
    // lifetime is explicit because GL may be gone before TLS is destroyed.
    static TEXTURES: ManuallyDrop<RefCell<[Slot; 2]>> =
        const { ManuallyDrop::new(RefCell::new([None, None])) };
}

fn source(card: Card, area: Rect) -> (usize, Rect) {
    let (page, row) = match card.suit {
        Suit::Spades => (0, 0.),
        Suit::Hearts => (0, 1.),
        Suit::Diamonds => (1, 0.),
        Suit::Clubs => (1, 1.),
    };
    (
        page,
        Rect::new(
            area.x + f32::from(card.rank.value() - 1) * 124.,
            area.y + row * 171.,
            area.w,
            area.h,
        ),
    )
}

fn decode(data: &[u8]) -> Option<Image> {
    let image = Image::from_file_with_format(data, None).ok()?;
    ((image.width, image.height) == (1612, 342)).then_some(image)
}

/// Tint the ink on numbered cards without changing alpha or the court art.
/// The second atlas has diamonds above clubs. Both get matching vector indices.
fn tint_pips(image: &mut Image) {
    for (i, pixel) in image.get_image_data_mut().iter_mut().enumerate() {
        let x = i % 1612;
        let y = i / 1612;
        if x >= 124 * 10 || pixel[3] == 0 {
            continue;
        }
        let [r, g, b, _] = *pixel;
        let ink = if y < 171 {
            [27, 79, 176]
        } else {
            [20, 105, 46]
        };
        let shade = r.min(g).min(b);
        if shade < 215 {
            for (p, c) in pixel[..3].iter_mut().zip(ink) {
                *p = (c + (255 - c) * u32::from(shade) / 255) as u8;
            }
        }
    }
}

fn load(deck: &Deck, four: bool) -> Option<[Texture2D; 2]> {
    let mut dc = decode(deck.pages[1])?;
    if four {
        tint_pips(&mut dc);
    }
    Some([decode(deck.pages[0])?, dc].map(|image| {
        let texture = Texture2D::from_image(&image);
        texture.set_filter(deck.filter);
        texture
    }))
}

pub(super) fn draw(r: Rect, card: Card, theme: FaceTheme) -> bool {
    let Some(deck) = deck(theme) else {
        return false;
    };
    let key = (theme, crate::appearance::four_colour_suits());
    TEXTURES.with(|cache| {
        let mut slots = cache.borrow_mut();
        if !matches!(slots[0], Some((t, _)) if t == key) {
            slots.swap(0, 1);
            if !matches!(slots[0], Some((t, _)) if t == key) {
                slots[0] = Some((key, load(&deck, key.1)));
            }
        }
        let Some((_, Some(textures))) = &slots[0] else {
            return false;
        };
        let (page, crop) = source(card, deck.area);
        draw_texture_ex(
            &textures[page],
            r.x,
            r.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(r.size()),
                source: Some(crop),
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
        for theme in FaceTheme::ALL.into_iter().skip(3) {
            let deck = deck(theme).unwrap();
            let images = deck.pages.map(|bytes| decode(bytes).unwrap());
            for (page, suit, row) in [
                (0, Suit::Spades, 0),
                (0, Suit::Hearts, 1),
                (1, Suit::Diamonds, 0),
                (1, Suit::Clubs, 1),
            ] {
                let image = &images[page];
                for (col, rank) in Rank::ALL.into_iter().enumerate() {
                    let (p, r) = source(Card { suit, rank }, deck.area);
                    assert_eq!(
                        (p, r),
                        (
                            page,
                            Rect::new(
                                deck.area.x + (col * 124) as f32,
                                deck.area.y + (row * 171) as f32,
                                deck.area.w,
                                deck.area.h
                            )
                        )
                    );
                    assert_eq!(image.get_pixel((col * 124) as u32, r.y as u32 + 40).a, 0.);
                    assert!(image.get_pixel(r.center().x as u32, r.center().y as u32).a > 0.);
                }
            }
        }
        assert!(decode(b"not an atlas").is_none());
        assert!(deck(FaceTheme::Classic).is_none());
    }
}
