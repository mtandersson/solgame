use crate::{
    appearance::Appearance,
    art::{card_back_themed, centered, face_themed, plate, rgb, words, BackTheme, FaceTheme},
};
use macroquad::prelude::*;
use solgame_core::{Card, Rank, Suit};

pub const BUTTON: Rect = crate::chrome::Tool::Look.rect();
pub const CLOSE: Rect = Rect::new(724., 612., 106., 30.);

/// Reduced motion, abandonment confirmation and elapsed time.
const ROWS: usize = 4;

pub const fn row_rect(index: usize) -> Rect {
    Rect::new(183., 484. + 34. * index as f32, 520., 28.)
}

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
        .or_else(|| {
            (0..ROWS)
                .find(|&i| row_rect(i).contains(mouse))
                .map(|i| i + 3)
        })
}

pub fn draw(look: Appearance, focus: usize, mouse: Vec2, width: f32, height: f32) {
    draw_rectangle(0., 0., width, height, Color::new(0.03, 0.06, 0.04, 0.83));
    plate(Rect::new(152., 93., 696., 557.), 6., rgb(0xc3cfdd));
    plate(Rect::new(153., 94., 694., 555.), 5., rgb(0xf7f9fc));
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
        FaceTheme::Illustrated => "Illustrated",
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
    let rows = [
        (
            "Reduced motion (no deal or win animations)",
            look.reduced_motion,
            "M",
        ),
        (
            "Ask before abandoning a deal in progress",
            look.confirm_abandon,
            "",
        ),
        ("Show elapsed time", look.show_timer, ""),
        (
            "Show a notice when no useful moves remain",
            look.show_stuck,
            "",
        ),
    ];
    for (i, (label, on, key)) in rows.into_iter().enumerate() {
        let r = row_rect(i);
        if focus == i + 3 {
            plate(
                Rect::new(r.x - 2., r.y - 2., r.w + 4., r.h + 4.),
                6.,
                rgb(0x2a6fd6),
            );
        }
        plate(
            Rect::new(r.x - 1., r.y - 1., r.w + 2., r.h + 2.),
            4.,
            rgb(0xc3cfdd),
        );
        plate(
            r,
            4.,
            rgb(if r.contains(mouse) {
                0xe3ecf8
            } else {
                0xffffff
            }),
        );
        let boxr = Rect::new(r.x + 8., r.y + 6., 16., 16.);
        plate(boxr, 2., rgb(if on { 0x2a6fd6 } else { 0x8a96a5 }));
        if !on {
            plate(
                Rect::new(boxr.x + 1., boxr.y + 1., 14., 14.),
                1.,
                rgb(0xffffff),
            );
        } else {
            draw_line(
                boxr.x + 3.,
                boxr.y + 8.,
                boxr.x + 7.,
                boxr.y + 12.,
                2.,
                rgb(0xffffff),
            );
            draw_line(
                boxr.x + 7.,
                boxr.y + 12.,
                boxr.x + 13.,
                boxr.y + 4.,
                2.,
                rgb(0xffffff),
            );
        }
        words(label, r.x + 34., r.y + 20., 17., rgb(0x1b2430));
        if !key.is_empty() {
            words(key, r.x + r.w - 22., r.y + 20., 15., rgb(0x55606e));
        }
    }
    words(
        "Tab / arrows: choose    Enter: change    A or Esc: return",
        184.,
        638.,
        16.,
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
        CLOSE.y + 21.,
        17.,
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
            assert!(!rect.overlaps(&row_rect(0)));
        }
        for i in 0..ROWS {
            let row = row_rect(i);
            assert!(!row.overlaps(&CLOSE));
            assert_eq!(choice_at(vec2(row.x + 2., row.y + 2.)), Some(i + 3));
            for j in 0..i {
                assert!(!row.overlaps(&row_rect(j)));
            }
        }
    }
}
