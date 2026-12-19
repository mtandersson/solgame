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
        FaceTheme::Illustrated => deck!(
            "illustrated-spades-hearts.png",
            "illustrated-diamonds-clubs.png"
        ),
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

type Slot = Option<(FaceTheme, Option<[Texture2D; 2]>)>;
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

fn load(deck: &Deck) -> Option<[Texture2D; 2]> {
    Some(
        [decode(deck.pages[0])?, decode(deck.pages[1])?].map(|image| {
            let texture = Texture2D::from_image(&image);
            texture.set_filter(deck.filter);
            texture
        }),
    )
}

pub(super) fn draw(r: Rect, card: Card, theme: FaceTheme) -> bool {
    let Some(deck) = deck(theme) else {
        return false;
    };
    TEXTURES.with(|cache| {
        let mut slots = cache.borrow_mut();
        if !matches!(slots[0], Some((t, _)) if t == theme) {
            slots.swap(0, 1);
            if !matches!(slots[0], Some((t, _)) if t == theme) {
                slots[0] = Some((theme, load(&deck)));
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
