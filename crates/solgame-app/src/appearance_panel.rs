use crate::{
    appearance::Appearance,
    art::{card_back_themed, centered, face_themed, plate, rgb, words, BackTheme, FaceTheme},
};
use macroquad::prelude::*;
use solgame_core::{Card, Rank, Suit};

pub const BUTTON: Rect = crate::chrome::Tool::Look.rect();
pub const MOTION: Rect = Rect::new(183., 484., 300., 28.);
pub const CLOSE: Rect = Rect::new(704., 526., 106., 36.);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Help,
    Appearance,
}

/// Only an open panel's own key or close button dismisses it. If both open
/// shortcuts arrive together, help wins deterministically.
pub fn route(
    current: Option<Panel>,
    help: bool,
    appearance: bool,
    escape: bool,
    eligible: bool,
) -> Option<Panel> {
    match current {
        Some(Panel::Help) if escape || help => None,
        Some(Panel::Appearance) if escape || appearance => None,
        Some(panel) => Some(panel),
        None if eligible && !escape && help => Some(Panel::Help),
        None if eligible && !escape && appearance => Some(Panel::Appearance),
        None => None,
    }
}

fn choice_rect(index: usize) -> Rect {
    Rect::new(183. + 217. * index as f32, 215., 198., 261.)
}

pub fn choice_at(mouse: Vec2) -> Option<usize> {
    (0..3)
        .find(|&index| choice_rect(index).contains(mouse))
        .or_else(|| MOTION.contains(mouse).then_some(3))
}

pub fn draw(look: Appearance, focus: usize, mouse: Vec2, width: f32, height: f32) {
    draw_rectangle(0., 0., width, height, Color::new(0.03, 0.06, 0.04, 0.83));
    plate(Rect::new(152., 93., 696., 493.), 6., rgb(0xc3cfdd));
    plate(Rect::new(153., 94., 694., 491.), 5., rgb(0xf7f9fc));
    plate(Rect::new(153., 94., 694., 34.), 5., rgb(0xdce7f4));
    words("Options", 169., 117., 16., rgb(0x1b2a3a));
    words("Appearance", 183., 160., 30., rgb(0x1b2430));
    words(
        "Preview your current choices. Changes apply immediately.",
        184.,
        190.,
        18.,
        rgb(0x55606e),
    );
    let faces = match look.face {
        FaceTheme::Classic => "Classic",
        FaceTheme::LargeIndex => "Large index",
        FaceTheme::Traditional => "Traditional",
    };
    let backs = match look.back {
        BackTheme::Lattice => "Lattice",
        BackTheme::Beacon => "Beacon",
        BackTheme::BlueDiagonal => "Blue diagonal",
        BackTheme::RedDiagonal => "Red diagonal",
        BackTheme::GreenDots => "Green dots",
        BackTheme::VioletPlaid => "Violet plaid",
    };
    for (index, ((heading, key), label)) in [
        (("Table", "F2"), look.table.label()),
        (("Card faces", "F3"), faces),
        (("Card backs", "F4"), backs),
    ]
    .into_iter()
    .enumerate()
    {
        let r = choice_rect(index);
        let x = r.x + r.w / 2.;
        if index == focus {
            plate(
                Rect::new(r.x - 2., r.y - 2., r.w + 4., r.h + 4.),
                8.,
                rgb(0x2a6fd6),
            );
        }
        plate(
            r,
            5.,
            rgb(if r.contains(mouse) {
                0xe3ecf8
            } else {
                0xffffff
            }),
        );
        centered(heading, x, r.y + 32., 22., rgb(0x1b2430));
        if index == 0 {
            look.table
                .draw(Rect::new(r.x + 18., r.y + 80., r.w - 36., 93.));
        } else {
            let card = Rect::new(x - 44., r.y + 62., 88., 121.);
            if index == 1 {
                face_themed(
                    card,
                    Card {
                        suit: Suit::Hearts,
                        rank: Rank::Seven,
                    },
                    look.face,
                );
            } else {
                card_back_themed(card, look.back);
            }
        }
        centered(label, x, r.y + 215., 20., rgb(0x1b2430));
        centered(
            &format!("Change · {key}"),
            x,
            r.y + 244.,
            16.,
            rgb(0x2a5ea8),
        );
    }
    if focus == 3 {
        plate(
            Rect::new(MOTION.x - 2., MOTION.y - 2., MOTION.w + 4., MOTION.h + 4.),
            8.,
            rgb(0x2a6fd6),
        );
    }
    plate(
        Rect::new(MOTION.x - 1., MOTION.y - 1., MOTION.w + 2., MOTION.h + 2.),
        4.,
        rgb(0xc3cfdd),
    );
    plate(
        MOTION,
        4.,
        rgb(if MOTION.contains(mouse) {
            0xe3ecf8
        } else {
            0xffffff
        }),
    );
    centered(
        if look.reduced_motion {
            "Reduced motion: on · M"
        } else {
            "Reduced motion: off · M"
        },
        MOTION.x + MOTION.w / 2.,
        MOTION.y + 20.,
        17.,
        rgb(0x1b2430),
    );
    words(
        "Tab / arrows: choose     Enter: change",
        184.,
        542.,
        18.,
        rgb(0x55606e),
    );
    words(
        "A or Esc: return to the deal",
        184.,
        570.,
        18.,
        rgb(0x55606e),
    );
    plate(
        CLOSE,
        4.,
        rgb(if CLOSE.contains(mouse) {
            0x1f5fbf
        } else {
            0x2a6fd6
        }),
    );
    centered(
        "Close",
        CLOSE.x + CLOSE.w / 2.,
        CLOSE.y + 24.,
        18.,
        rgb(0xffffff),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panels_do_not_stack_and_respect_eligibility() {
        assert!(route(None, false, true, false, false).is_none());
        assert!(route(None, false, true, true, true).is_none());
        assert_eq!(
            route(None, true, true, false, true).map(|p| p == Panel::Help),
            Some(true)
        );
        let opened = route(None, false, true, false, true);
        assert_eq!(opened.map(|p| p == Panel::Appearance), Some(true));
        assert_eq!(
            route(opened, true, false, false, true).map(|p| p == Panel::Appearance),
            Some(true)
        );
        assert!(route(opened, false, true, false, true).is_none());
    }
    #[test]
    fn named_preview_targets_are_distinct_from_close() {
        for index in 0..3 {
            let rect = choice_rect(index);
            assert_eq!(choice_at(vec2(rect.x + 2., rect.y + 2.)), Some(index));
            assert!(!rect.overlaps(&CLOSE));
            assert!(!rect.overlaps(&MOTION));
        }
        assert!(!MOTION.overlaps(&CLOSE));
        assert_eq!(choice_at(vec2(MOTION.x + 2., MOTION.y + 2.)), Some(3));
    }
}
