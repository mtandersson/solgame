//! Opt-in FreeCell adapter. Game layout, accessibility and existing art stay local.
use std::cell::{Cell, RefCell};

use card_table_macroquad::{CardRenderer, CardSide, CardSprite, Rect, StandardFace, Suit};
use macroquad::prelude::{Rect as WorldRect, screen_dpi_scale, screen_width};
use solgame_core::{Card, Suit as GameSuit};

use crate::art::{BackTheme, FaceTheme};

thread_local! {
    static RENDERER: RefCell<Option<CardRenderer>> = const { RefCell::new(None) };
    static FREECELL: Cell<bool> = const { Cell::new(false) };
}

/// Owns the cached textures until the main function leaves its render context.
pub struct RendererLifetime;
impl RendererLifetime {
    pub fn start(enabled: bool) -> Self {
        if enabled {
            match CardRenderer::standard() {
                Ok(renderer) => RENDERER.with(|slot| *slot.borrow_mut() = Some(renderer)),
                Err(error) => eprintln!("Shared card art unavailable: {error:?}"),
            }
        }
        Self
    }
}
impl Drop for RendererLifetime {
    fn drop(&mut self) {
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
    theme == FaceTheme::Classic && !contrast && !four_suits
}

fn standard_back(theme: BackTheme, contrast: bool) -> bool {
    theme == BackTheme::Lattice && !contrast
}

pub fn face(rect: WorldRect, card: Card, theme: FaceTheme) -> bool {
    if !(FREECELL.get()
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
    StandardFace::new(suit, card.rank.value()).is_some_and(|face| draw(rect, CardSide::Front(face)))
}

pub fn back(rect: WorldRect, theme: BackTheme) -> bool {
    FREECELL.get()
        && standard_back(theme, crate::view_options::current().contrast)
        && draw(rect, CardSide::Back)
}

fn draw(rect: WorldRect, side: CardSide) -> bool {
    RENDERER.with(|slot| {
        let renderer = slot.borrow();
        let Some(renderer) = renderer.as_ref() else {
            return false;
        };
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
            .filter(|face| *face != FaceTheme::Classic)
        {
            assert!(!standard_face(face, false, false));
        }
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
