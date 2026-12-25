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
        FaceTheme::Illustrated => Deck {
            // The same pages as the shared card library, so that they are bundled once.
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

/// The suit colours for diamonds and clubs: on number cards everywhere, on courts
/// only on the ranks and suits in their corners, which keeps the pictures as they
/// are. The second atlas has diamonds above clubs.
fn tint_suits(image: &mut Image, theme: FaceTheme, area: Rect) {
    for suit in [Suit::Diamonds, Suit::Clubs] {
        let tint = Tint::new(theme, suit);
        for rank in Rank::ALL {
            let (_, card) = source(Card { suit, rank }, area);
            tint.recolour(image.get_image_data_mut(), 1612, card, rank);
        }
    }
}

fn pixels(r: Rect) -> impl Iterator<Item = (usize, usize)> {
    let (left, right) = (r.x as usize, r.right() as usize);
    (r.y as usize..r.bottom() as usize).flat_map(move |y| (left..right).map(move |x| (x, y)))
}

/// A card drawn at another size than in the atlas gets the same colours.
pub(super) fn tint_drawing(image: &mut Image, card: Card, theme: FaceTheme) {
    let (width, height) = (image.width(), image.height());
    let whole = Rect::new(0., 0., width as f32, height as f32);
    let data = image.get_image_data_mut();
    Tint::new(theme, card.suit).recolour(data, width, whole, card.rank);
}

/// How to give the ink of one suit in a deck its colour of four.
struct Tint {
    theme: FaceTheme,
    ink: [f32; 3],
    paper: [f32; 3],
    printed: [f32; 3],
}

impl Tint {
    fn new(theme: FaceTheme, suit: Suit) -> Self {
        let parts = |c: Color| [c.r, c.g, c.b].map(|part| part * 255.);
        Self {
            theme,
            ink: parts(super::suit_ink(suit, theme, true)),
            paper: parts(super::rgb(theme.plate().1)),
            printed: parts(super::suit_ink(suit, theme, false)),
        }
    }

    /// How much paper shows through, so that smooth edges stay smooth. Green is low
    /// in red ink as well as in black.
    fn share_of_paper(&self, pixel: [u8; 4]) -> f32 {
        (f32::from(pixel[1]) - self.printed[1]) / (self.paper[1] - self.printed[1])
    }

    /// Whether the pixel is printed ink, thinned with paper or not.
    fn is_printed(&self, pixel: [u8; 4]) -> bool {
        let paper = self.share_of_paper(pixel).clamp(0., 1.);
        let mix = self.printed.into_iter().zip(self.paper);
        pixel[3] > 0
            && paper <= 0.85
            && mix.zip(pixel).all(|((ink, white), part)| {
                (ink + (white - ink) * paper - f32::from(part)).abs() < 40.
            })
    }

    /// Colour what the card in `card` prints in the ink of its suit, by whole marks:
    /// those that do not run into the edge of a number card, or in a court card into
    /// the picture. `data` has `width` pixels to a line.
    fn recolour(&self, data: &mut [[u8; 4]], width: usize, card: Rect, rank: Rank) {
        let Some(deck) = deck(self.theme) else {
            return;
        };
        let scale = card.size() / deck.area.size();
        let grown = |r: Rect, by: f32| {
            let by = by * scale;
            Rect::new(r.x - by.x, r.y - by.y, r.w + 2. * by.x, r.h + 2. * by.y)
        };
        let within = if rank.value() <= 10 {
            vec![grown(card, -2.)]
        } else if let Some([rank, suit]) = index_parts(self.theme) {
            let corner = rank.combine_with(suit);
            let size = corner.size() * scale;
            let top = card.point() + (corner.point() - deck.area.point()) * scale;
            let turned = card.point() * 2. + card.size() - top - size;
            // The lower corner is not an exact half turn in every deck.
            [top, turned]
                .map(|start| grown(Rect::new(start.x, start.y, size.x, size.y), 3.))
                .to_vec()
        } else {
            return;
        };
        let mut open = vec![false; data.len()];
        for (x, y) in pixels(card) {
            open[y * width + x] = self.is_printed(data[y * width + x]);
        }
        for (x, y) in pixels(card) {
            if !std::mem::take(&mut open[y * width + x]) {
                continue;
            }
            let mut mark = vec![(x, y)];
            let mut next = 0;
            while let Some(&(x, y)) = mark.get(next) {
                next += 1;
                for y in y.saturating_sub(1)..(y + 2).min(data.len() / width) {
                    for x in x.saturating_sub(1)..(x + 2).min(width) {
                        if std::mem::take(&mut open[y * width + x]) {
                            mark.push((x, y));
                        }
                    }
                }
            }
            let inside = |r: &Rect| {
                mark.iter()
                    .all(|&(x, y)| r.contains(vec2(x as f32 + 0.5, y as f32 + 0.5)))
            };
            // A frame in another red only looks like thin ink where it fades out.
            let solid = |&(x, y): &(usize, usize)| self.share_of_paper(data[y * width + x]) < 0.3;
            if mark.iter().any(solid) && within.iter().any(inside) {
                for (x, y) in mark {
                    self.apply(&mut data[y * width + x]);
                }
            }
        }
    }

    fn apply(&self, pixel: &mut [u8; 4]) {
        let paper = self.share_of_paper(*pixel);
        if pixel[3] == 0 || paper > 0.85 {
            return;
        }
        for (part, (ink, white)) in pixel.iter_mut().zip(self.ink.into_iter().zip(self.paper)) {
            *part = (ink + (white - ink) * paper.max(0.)).round() as u8;
        }
    }
}

fn load(deck: &Deck, theme: FaceTheme, four: bool) -> Option<[Texture2D; 2]> {
    let mut dc = decode(deck.pages[1])?;
    if four {
        tint_suits(&mut dc, theme, deck.area);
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

/// Whether the printed corners of this deck are good enough to show four suit
/// colours. The others get an index drawn by us.
pub(super) fn tints_corners(theme: FaceTheme) -> bool {
    index_parts(theme).is_some()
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
                slots[0] = Some((key, load(&deck, theme, key.1)));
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
    if theme == FaceTheme::English && super::svg::draw_face(r, card) {
        return true;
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

    /// Number cards change all their ink. Courts change the marks in their corners,
    /// whole, and nothing else.
    #[test]
    fn four_colours_reach_pips_and_corners_but_no_court_art() {
        for theme in FaceTheme::ALL.into_iter().filter(|&t| tints_corners(t)) {
            let deck = deck(theme).unwrap();
            let plain = decode(deck.pages[1]).unwrap();
            let mut four = decode(deck.pages[1]).unwrap();
            tint_suits(&mut four, theme, deck.area);
            for suit in [Suit::Diamonds, Suit::Clubs] {
                let tint = Tint::new(theme, suit);
                for rank in Rank::ALL {
                    let (_, card) = source(Card { suit, rank }, deck.area);
                    let changed: Vec<_> = pixels(card)
                        .filter(|&(x, y)| {
                            let at = (x as u32, y as u32);
                            plain.get_pixel(at.0, at.1) != four.get_pixel(at.0, at.1)
                        })
                        .collect();
                    let edge = Rect::new(card.x + 6., card.y + 6., card.w - 12., card.h - 12.);
                    if rank.value() <= 10 {
                        let on_edge = |&(x, y): &(usize, usize)| {
                            !edge.contains(vec2(x as f32 + 0.5, y as f32 + 0.5))
                                && index_parts(theme).unwrap().iter().all(|part| {
                                    let at = part.offset(card.point() - deck.area.point());
                                    let near =
                                        Rect::new(at.x - 3., at.y - 3., at.w + 6., at.h + 6.);
                                    let turned = card.point() * 2. + card.size()
                                        - vec2(x as f32 + 0.5, y as f32 + 0.5);
                                    !near.contains(vec2(x as f32 + 0.5, y as f32 + 0.5))
                                        && !near.contains(turned)
                                })
                        };
                        assert_eq!(
                            changed.iter().find(|at| on_edge(at)),
                            None,
                            "{theme:?} {suit:?} {rank:?}"
                        );
                        assert!(changed.len() > 150, "{theme:?} {suit:?} {rank:?}");
                        continue;
                    }
                    for &(x, y) in &changed {
                        assert!(tint.is_printed(plain.get_image_data()[y * 1612 + x]));
                    }
                    for part in index_parts(theme).unwrap() {
                        let at = part.offset(card.point() - deck.area.point());
                        let turned = card.point() * 2. + card.size() - at.point() - at.size();
                        // Both copies of a mark have as many pixels, give or take.
                        let [top, bottom] = [at.point(), turned].map(|start| {
                            let r = Rect::new(start.x - 3., start.y - 3., at.w + 6., at.h + 6.);
                            pixels(r).filter(|at| changed.contains(at)).count() as f32
                        });
                        assert!(
                            top > 30. && (top / bottom - 1.).abs() < 0.25,
                            "{theme:?} {suit:?} {rank:?}: {top} and {bottom}"
                        );
                    }
                }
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
