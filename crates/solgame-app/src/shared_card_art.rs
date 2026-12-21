//! Opt-in FreeCell adapter. Game layout, accessibility and existing art stay local.
use std::cell::{Cell, RefCell};

use card_table_macroquad::{CardRenderer, CardSide, CardSprite, Rect, StandardFace, Suit};
use macroquad::prelude::{screen_dpi_scale, screen_width, Rect as WorldRect};
use solgame_core::{Card, Suit as GameSuit};

use crate::art::{BackTheme, FaceTheme};

thread_local! {
    static RENDERER: RefCell<Option<(CardRenderer, FaceTheme, BackTheme)>> = const { RefCell::new(None) };
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static FREECELL: Cell<bool> = const { Cell::new(false) };
}

/// Owns the cached textures until the main function leaves its render context.
pub struct RendererLifetime;
impl RendererLifetime {
    pub fn start(enabled: bool) -> Self {
        ENABLED.set(enabled);
        Self
    }
}
impl Drop for RendererLifetime {
    fn drop(&mut self) {
        ENABLED.set(false);
        RENDERER.with(|slot| drop(slot.take()));
    }
}

/// Restrict the optional skin to a single FreeCell board or flight pass.
pub struct FreeCellScope(bool);
pub fn for_freecell() -> FreeCellScope {
    FreeCellScope(FREECELL.replace(true))
}
impl Drop for FreeCellScope {
    fn drop(&mut self) {
        FREECELL.set(self.0);
    }
}

fn standard_face(theme: FaceTheme, contrast: bool, four_suits: bool) -> bool {
    matches!(theme, FaceTheme::Classic | FaceTheme::Illustrated) && !contrast && !four_suits
}

fn standard_back(theme: BackTheme, contrast: bool) -> bool {
    matches!(theme, BackTheme::Lattice | BackTheme::Crown) && !contrast
}

pub fn face(rect: WorldRect, card: Card, theme: FaceTheme) -> bool {
    if !(ENABLED.get()
        && FREECELL.get()
        && standard_face(
            theme,
            crate::view_options::current().contrast,
            crate::appearance::four_colour_suits(),
        ))
    {
        return false;
    }
    let suit = match card.suit {
        GameSuit::Spades => Suit::Spades,
        GameSuit::Hearts => Suit::Hearts,
        GameSuit::Clubs => Suit::Clubs,
        GameSuit::Diamonds => Suit::Diamonds,
    };
    StandardFace::new(suit, card.rank.value())
        .is_some_and(|face| draw(rect, CardSide::Front(face), Some(theme), None))
}

pub fn back(rect: WorldRect, theme: BackTheme) -> bool {
    // Existing skins keep their previous behavior when the pilot is off.
    // The newly selected crown is also drawn in its preferences preview.
    (theme == BackTheme::Crown || (ENABLED.get() && FREECELL.get()))
        && standard_back(theme, crate::view_options::current().contrast)
        && draw(rect, CardSide::Back, None, Some(theme))
}
fn faces(theme: FaceTheme) -> card_table_macroquad::AtlasSet<'static, 52> {
    if theme == FaceTheme::Illustrated {
        card_table_assets::illustrated_faces()
    } else {
        card_table_assets::classic_faces()
    }
}
fn back_art(theme: BackTheme) -> card_table_macroquad::AtlasSet<'static, 1> {
    if theme == BackTheme::Crown {
        card_table_assets::crown_back()
    } else {
        card_table_assets::neutral_back()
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
        let sprite = CardSprite::new(Rect::new(rect.x, rect.y, rect.w, rect.h), side);
        renderer.draw(&sprite, scale);
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pilot_keeps_selected_skins_and_accessibility_paths() {
        assert!(standard_face(FaceTheme::Classic, false, false));
        assert!(standard_back(BackTheme::Lattice, false));
        assert!(!standard_face(FaceTheme::Classic, true, false));
        assert!(!standard_face(FaceTheme::Classic, false, true));
        assert!(!standard_back(BackTheme::Lattice, true));
        for face in FaceTheme::ALL
            .into_iter()
            .filter(|face| !matches!(face, FaceTheme::Classic | FaceTheme::Illustrated))
        {
            assert!(!standard_face(face, false, false));
        }
        assert!(standard_face(FaceTheme::Illustrated, false, false));
        assert!(!standard_face(FaceTheme::Illustrated, false, true));
        assert!(standard_back(BackTheme::Crown, false));
        assert!(!standard_back(BackTheme::Crown, true));
        assert!(!standard_back(BackTheme::Beacon, false));
    }
    #[test]
    fn pilot_scope_restores_the_non_freecell_path() {
        assert!(!FREECELL.get());
        {
            let _scope = for_freecell();
            assert!(FREECELL.get());
            {
                let _nested = for_freecell();
                assert!(FREECELL.get());
            }
            assert!(FREECELL.get());
        }
        assert!(!FREECELL.get());
    }
}
