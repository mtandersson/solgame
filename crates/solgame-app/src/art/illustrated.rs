//! Optional illustrated face textures; the board still owns its hit rectangles.
use super::FaceTheme;
use crate::own_faces;
use macroquad::prelude::*;
use solgame_core::{Card, Rank, Suit};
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
        FaceTheme::English => deck!("english-sh.png", "english-dc.png"),
        FaceTheme::Cartoon => deck!("cartoon-spades-hearts.png", "cartoon-diamonds-clubs.png"),
        FaceTheme::RetroPixel => Deck {
            area: Rect::new(6., 5., 112., 160.),
            filter: FilterMode::Nearest,
            ..deck!("pixel-sh.png", "pixel-dc.png")
        },
        _ => return None,
    })
}

/// Whether this theme's faces are pictures rather than drawn in code.
pub(super) fn has(theme: FaceTheme) -> bool {
    if let FaceTheme::Own(place) = theme {
        return own_faces::has(place);
    }
    deck(theme).is_some()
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

/// Where a deck prints its corner rank and suit, within a card's cell.
/// Woodcut's are too small to enlarge.
fn index_parts(theme: FaceTheme) -> Option<[Rect; 2]> {
    Some(match theme {
        FaceTheme::Illustrated => [Rect::new(4., 4., 15., 23.), Rect::new(3., 27., 17., 17.)],
        FaceTheme::Ornamental => [Rect::new(6., 11., 28., 30.), Rect::new(7., 43., 25., 32.)],
        FaceTheme::English => [Rect::new(4., 9., 15., 21.), Rect::new(5., 29., 14., 17.)],
        FaceTheme::Cartoon => [Rect::new(6., 10., 29., 25.), Rect::new(6., 36., 32., 31.)],
        FaceTheme::RetroPixel => [Rect::new(10., 13., 14., 14.), Rect::new(12., 29., 10., 12.)],
        _ => return None,
    })
}

/// How much further down the tail of these decks' Queen reaches.
fn queen_tail(theme: FaceTheme, rank: Rank) -> f32 {
    match (theme, rank.value()) {
        (FaceTheme::Ornamental, 12) => 4.,
        (FaceTheme::Cartoon, 12) => 2.,
        _ => 0.,
    }
}

/// The printed corner index as shares of the card, for covering it up.
pub(super) fn index_area(theme: FaceTheme) -> Option<Rect> {
    if let FaceTheme::Own(place) = theme {
        // Nobody knows how wide it is; this is enough for most.
        let bottom = own_faces::corner(place)? + 0.01;
        return Some(Rect::new(0.02, 0.015, 0.2, bottom - 0.015));
    }
    let area = deck(theme)?.area;
    let [rank, suit] = index_parts(theme)?;
    let both = rank.combine_with(suit);
    Some(Rect::new(
        (both.x - area.x) / area.w,
        (both.y - area.y) / area.h,
        both.w / area.w,
        both.h / area.h,
    ))
}

/// The share of the card above the bottom of its corner suit.
pub(super) fn corner_share(theme: FaceTheme) -> Option<f32> {
    if let FaceTheme::Own(place) = theme {
        return own_faces::corner(place);
    }
    let area = deck(theme)?.area;
    let bottom = index_parts(theme).map_or(36., |[_, suit]| suit.bottom());
    Some((bottom - area.y) / area.h)
}

/// A rank with nothing else printed close to its corner suit symbol.
fn clear_suit(theme: FaceTheme) -> Rank {
    match theme {
        FaceTheme::Cartoon => Rank::ALL[10],
        _ => Rank::ALL[1],
    }
}

/// Draw the deck's own rank and suit side by side on the exposed strip of a
/// covered card. False if the deck has none to use.
pub(super) fn label(strip: Rect, card: Card, theme: FaceTheme) -> bool {
    let Some([rank, suit]) = index_parts(theme) else {
        return false;
    };
    let clear = Card {
        rank: clear_suit(theme),
        ..card
    };
    let height = strip.h * 0.76;
    let widths = [rank, suit].map(|part| height * part.w / part.h);
    let shrink = ((strip.w - 9.) / (widths[0] + widths[1] + 2.)).min(1.);
    let mut x = strip.x + 4.;
    with_textures(theme, |textures| {
        let parts = [
            (card, rank, queen_tail(theme, card.rank)),
            (clear, suit, 0.),
        ];
        for ((card, part, tail), width) in parts.into_iter().zip(widths) {
            let (page, mut crop) = source(card, part);
            crop.h += tail;
            let size = vec2(width, height) * shrink;
            let top = strip.y + (strip.h - size.y) / 2. + 0.6;
            let size = vec2(size.x, size.y * crop.h / part.h);
            // Smooth scaling would mix in what lies just outside the crop.
            let inset = Rect::new(crop.x + 0.5, crop.y + 0.5, crop.w - 1., crop.h - 1.);
            draw_texture_ex(
                &textures[page],
                x,
                top,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(size),
                    source: Some(inset),
                    ..Default::default()
                },
            );
            x += size.x + 2.;
        }
    })
}

fn with_textures(theme: FaceTheme, paint: impl FnOnce(&[Texture2D; 2])) -> bool {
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
        paint(textures);
        true
    })
}

pub(super) fn draw(r: Rect, card: Card, theme: FaceTheme) -> bool {
    if let FaceTheme::Own(place) = theme {
        return own_faces::draw(r, card, place);
    }
    let Some(deck) = deck(theme) else {
        return false;
    };
    with_textures(theme, |textures| {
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
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ink and paper of a covered card come from the pictures beside it.
    #[test]
    fn covered_cards_use_the_paper_and_ink_of_their_deck() {
        for theme in FaceTheme::ALL.into_iter().filter(|&theme| has(theme)) {
            let deck = deck(theme).unwrap();
            let images = deck.pages.map(|bytes| decode(bytes).unwrap());
            for suit in [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs] {
                let near = |wanted: Color, tolerance: f32| {
                    Rank::ALL[..10]
                        .iter()
                        .flat_map(|&rank| {
                            let (page, r) = source(Card { suit, rank }, deck.area);
                            let image = &images[page];
                            (0..r.w as u32 * r.h as u32).map(move |i| {
                                let (x, y) = (i % r.w as u32, i / r.w as u32);
                                image.get_pixel(r.x as u32 + x, r.y as u32 + y)
                            })
                        })
                        .filter(|p| {
                            p.a == 1.
                                && (p.r - wanted.r).abs() < tolerance
                                && (p.g - wanted.g).abs() < tolerance
                                && (p.b - wanted.b).abs() < tolerance
                        })
                        .count()
                };
                let ink = super::super::suit_ink(suit, theme, false);
                assert!(near(ink, 0.02) > 500, "{theme:?} {suit:?} ink");
                let paper = super::super::rgb(theme.plate().1);
                assert!(near(paper, 0.05) > 20_000, "{theme:?} {suit:?} paper");
            }
        }
    }

    /// Every crop holds ink, and only paper along its border.
    #[test]
    fn corner_symbols_are_cut_out_whole() {
        for theme in FaceTheme::ALL {
            let Some([rank_part, suit_part]) = index_parts(theme) else {
                continue;
            };
            let images = deck(theme).unwrap().pages.map(|b| decode(b).unwrap());
            for suit in [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs] {
                for rank in Rank::ALL {
                    for part in [
                        Some(rank_part),
                        (rank == clear_suit(theme)).then_some(suit_part),
                    ] {
                        let Some(part) = part else { continue };
                        let (page, mut r) = source(Card { suit, rank }, part);
                        // The tail ends right above the suit.
                        let tail = if part == rank_part {
                            queen_tail(theme, rank)
                        } else {
                            0.
                        };
                        r.h += tail;
                        let ink = |x: f32, y: f32| {
                            let p = images[page].get_pixel((r.x + x) as u32, (r.y + y) as u32);
                            p.g.min(p.b) < 0.5
                        };
                        let (w, h) = (r.w as u32, r.h as u32);
                        let inside = (0..w * h).filter(|n| ink((n % w) as f32, (n / w) as f32));
                        assert!(inside.count() > 20, "{theme:?} {suit:?} {rank:?}");
                        if theme != FaceTheme::RetroPixel {
                            let sides = (0..h)
                                .any(|y| ink(0., y as f32) || ink(r.w - 1., y as f32))
                                // Illustrated's suits start right below the rank.
 || (theme != FaceTheme::Illustrated && (0..w).any(|x| ink(x as f32, 0.) || (tail == 0. && ink(x as f32, r.h - 1.))));
                            assert!(!sides, "{theme:?} {suit:?} {rank:?} is cut off");
                        }
                    }
                }
            }
        }
    }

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
