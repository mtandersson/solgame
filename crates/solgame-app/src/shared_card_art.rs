//! Cards drawn by the shared card library instead of our own art, to try it.
//!
//! `solgame --shared-card-art` draws the Classic and Illustrated faces and the
//! Lattice back with it, in every game. The Palace crown back always comes from
//! the library. Everything else keeps our own drawing.
use std::{cell::RefCell, mem::ManuallyDrop, sync::OnceLock};

use card_table::render::{
    AtlasSet, CardFraming, CardRenderer, CardSide, CardSprite, Rect, StandardFace, Suit,
};
use macroquad::prelude::{screen_dpi_scale, screen_width, Rect as WorldRect};
use solgame_core::{Card, Suit as GameSuit};

use crate::art::{BackTheme, FaceTheme};

thread_local! {
    // Never dropped, like the face atlases: GL may be gone before this is.
    static RENDERER: ManuallyDrop<RefCell<Option<(CardRenderer, FaceTheme, BackTheme)>>> =
        const { ManuallyDrop::new(RefCell::new(None)) };
}

fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::args_os().any(|arg| arg == "--shared-card-art"))
}

/// High contrast and four suit colours are only in our own drawing.
fn shares_face(theme: FaceTheme, contrast: bool, four_colours: bool) -> bool {
    matches!(theme, FaceTheme::Classic | FaceTheme::Illustrated) && !contrast && !four_colours
}

/// Draw a face with the library, or return false to use our own drawing.
pub fn face(rect: WorldRect, card: Card, theme: FaceTheme) -> bool {
    let contrast = crate::view_options::current().contrast;
    if !enabled() || !shares_face(theme, contrast, crate::appearance::four_colour_suits()) {
        return false;
    }
    let suit = match card.suit {
        GameSuit::Spades => Suit::Spades,
        GameSuit::Hearts => Suit::Hearts,
        GameSuit::Clubs => Suit::Clubs,
        GameSuit::Diamonds => Suit::Diamonds,
    };
    // A joker has no standard face.
    StandardFace::new(suit, card.rank.value())
        .filter(|_| !card.is_joker())
        .is_some_and(|face| draw(rect, CardSide::Front(face), Some(theme), None))
}

/// Draw a back with the library, or return false to use our own drawing.
pub fn back(rect: WorldRect, theme: BackTheme) -> bool {
    (theme == BackTheme::Crown || theme == BackTheme::Lattice && enabled())
        && draw(rect, CardSide::Back, None, Some(theme))
}

fn framing_for(side: CardSide, face: Option<FaceTheme>) -> CardFraming {
    // The pictures of Illustrated already include the edge of the card.
    match (side, face) {
        (CardSide::Front(_), Some(FaceTheme::Illustrated)) => CardFraming::ArtworkOnly,
        _ => CardFraming::Framed,
    }
}

fn faces(theme: FaceTheme) -> AtlasSet<'static, 52> {
    if theme == FaceTheme::Illustrated {
        card_table::assets::illustrated_faces()
    } else {
        card_table::assets::classic_faces()
    }
}

fn back_art(theme: BackTheme) -> AtlasSet<'static, 1> {
    if theme == BackTheme::Crown {
        card_table::assets::crown_back()
    } else {
        card_table::assets::neutral_back()
    }
}

fn draw(rect: WorldRect, side: CardSide, face: Option<FaceTheme>, back: Option<BackTheme>) -> bool {
    RENDERER.with(|slot| {
        let mut cache = slot.borrow_mut();
        if cache.is_none() {
            let (f, b) = (
                face.unwrap_or(FaceTheme::Classic),
                back.unwrap_or(BackTheme::Lattice),
            );
            let Ok(renderer) = CardRenderer::with_art(faces(f), back_art(b)) else {
                return false;
            };
            *cache = Some((renderer, f, b));
        }
        let Some((renderer, f, b)) = cache.as_mut() else {
            return false;
        };
        if let Some(new) = face.filter(|new| new != f) {
            if renderer.replace_faces(faces(new)).is_err() {
                return false;
            }
            *f = new;
        }
        if let Some(new) = back.filter(|new| new != b) {
            if renderer.replace_back(back_art(new)).is_err() {
                return false;
            }
            *b = new;
        }
        let scale = screen_width() * screen_dpi_scale() / crate::viewport::projected().w;
        let sprite = CardSprite::new(Rect::new(rect.x, rect.y, rect.w, rect.h), side)
            .with_framing(framing_for(side, face));
        renderer.draw(&sprite, scale);
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_shared_themes_without_accessibility_colours_leave_our_drawing() {
        for theme in FaceTheme::ALL {
            let shared = matches!(theme, FaceTheme::Classic | FaceTheme::Illustrated);
            assert_eq!(shares_face(theme, false, false), shared);
            assert!(!shares_face(theme, true, false));
            assert!(!shares_face(theme, false, true));
        }
    }

    #[test]
    fn only_illustrated_fronts_supply_their_own_frame() {
        let front = CardSide::Front(StandardFace::new(Suit::Spades, 12).unwrap());
        assert_eq!(
            framing_for(front, Some(FaceTheme::Illustrated)),
            CardFraming::ArtworkOnly
        );
        assert_eq!(
            framing_for(front, Some(FaceTheme::Classic)),
            CardFraming::Framed
        );
        assert_eq!(framing_for(CardSide::Back, None), CardFraming::Framed);
    }
}
