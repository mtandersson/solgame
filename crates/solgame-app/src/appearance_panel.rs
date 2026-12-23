use crate::palette::{self, palette};
use crate::{
    appearance::Appearance,
    art::{card_back_themed, centered, face_themed, plate, rgb, words},
    dialog_style,
};
use macroquad::prelude::*;
use solgame_core::{scoring::Mode as ScoringMode, Card, Rank, Suit};

pub const BUTTON: Rect = crate::chrome::Tool::Look.rect();
pub const CLOSE: Rect = Rect::new(728., 608., 104., 33.);
pub const CANCEL: Rect = Rect::new(608., 608., 104., 33.);
pub const RESTORE: Rect = Rect::new(168., 608., 172., 33.);
pub const COUNT: usize = 25;
const CHOICES: usize = 4;
pub const STYLE: usize = 9;
pub const INPUT: usize = 21;
pub const SINGLE: usize = 22;
pub const MODE: usize = 23;
pub const THEME: usize = 24;

/// The panel (#576) is centred in the window at its design size and shrinks to fit a small one, with paint and
/// hit-testing sharing one pointer mapping.
const OPTIONS: Rect = Rect::new(152., 93., 696., 557.);

fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::for_window(OPTIONS.size(), OPTIONS.h, OPTIONS.point())
}

/// The pointer in the Options panel's coordinates.
pub fn cursor() -> Vec2 {
    frame().cursor()
}
pub const FORCED_REVEALS: usize = 20;
pub const SCORING: usize = 15;
pub const SCORE_MODES: [ScoringMode; 3] =
    [ScoringMode::None, ScoringMode::Standard, ScoringMode::Vegas];
pub fn score_index(mode: ScoringMode) -> usize {
    SCORE_MODES
        .iter()
        .position(|&available| available == mode)
        .expect("all scoring modes have an option")
}
const SEGMENT_TITLE_SIZE: f32 = 16.;
const SEGMENT_TITLE_GAP: f32 = 7.;
fn segment(group: usize, i: usize) -> Rect {
    let width = if group == INPUT {
        106.
    } else if group == MODE {
        58.
    } else if matches!(group, STYLE | SCORING) {
        68.
    } else {
        120.
    };
    Rect::new(
        if group == STYLE { 696. } else { 514. } + width * i as f32,
        match group {
            MODE | STYLE => 307.,
            14 => 355.,
            10 => 440.,
            SCORING => 488.,
            INPUT => 558.,
            _ => unreachable!("only option segments have geometry"),
        },
        width - 3.,
        22.,
    )
}
/// The segment under the pointer, read in this panel's own coordinates.
pub fn segment_at() -> Option<(usize, usize)> {
    segment_at_point(cursor())
}

fn segment_at_point(mouse: Vec2) -> Option<(usize, usize)> {
    for (group, n) in [
        (MODE, palette::Mode::ALL.len()),
        (STYLE, palette::Style::ALL.len()),
        (10, 2),
        (14, 2),
        (SCORING, SCORE_MODES.len()),
        (INPUT, 3),
    ] {
        for i in 0..n {
            if segment(group, i).contains(mouse) {
                return Some((group, i));
            }
        }
    }
    None
}

const ROWS: usize = 12;
const fn row_focus(i: usize) -> usize {
    if i == 11 {
        SINGLE
    } else if i < 6 {
        i + 3
    } else if i == 10 {
        FORCED_REVEALS
    } else {
        i + 10
    }
}

/// Rows are grouped under headings (see `paint`): game behaviour, accessibility
/// and mouse on the left; their indices keep their meaning from `rows` in `paint`.
pub const fn row_rect(index: usize) -> Rect {
    const LEFT: f32 = 168.;
    match index {
        1 => Rect::new(LEFT, 290., 322., 19.),
        2 => Rect::new(LEFT, 312., 322., 19.),
        3 => Rect::new(LEFT, 334., 322., 19.),
        4 => Rect::new(LEFT, 356., 322., 19.),
        11 => Rect::new(LEFT, 566., 322., 19.),
        10 => Rect::new(LEFT, 378., 322., 19.),
        0 => Rect::new(LEFT, 436., 322., 19.),
        5 => Rect::new(LEFT, 458., 322., 19.),
        6..=9 => Rect::new(
            LEFT + 165. * (index % 2) as f32,
            516. + 22. * ((index - 6) / 2) as f32,
            157.,
            19.,
        ),
        _ => panic!("only rows 0 to 11 have geometry"),
    }
}

/// Keyboard order: the four previews, then each group top to bottom, left
/// column then right column, then the buttons.
const TAB_ORDER: [usize; COUNT] = [
    THEME,
    0,
    1,
    2,
    4,
    5,
    6,
    7,
    FORCED_REVEALS,
    3,
    8,
    16,
    17,
    18,
    19,
    SINGLE,
    MODE,
    STYLE,
    14,
    10,
    SCORING,
    INPUT,
    11,
    12,
    13,
];

/// The control after (or before) `focus` in keyboard order.
pub fn tab_step(focus: usize, back: bool) -> usize {
    // A stale focus starts the order over rather than skipping a control.
    let Some(at) = TAB_ORDER.iter().position(|&id| id == focus) else {
        return TAB_ORDER[if back { COUNT - 1 } else { 0 }];
    };
    TAB_ORDER[(at + if back { COUNT - 1 } else { 1 }) % COUNT]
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

/// Theme, table, faces and backs, from the left.
fn choice_rect(index: usize) -> Rect {
    Rect::new(168. + 169. * index as f32, 140., 157., 112.)
}

const fn choice_focus(index: usize) -> usize {
    if index == 0 {
        THEME
    } else {
        index - 1
    }
}

/// The control under the pointer, read in this panel's own coordinates.
pub fn choice_at() -> Option<usize> {
    choice_at_point(cursor())
}

fn choice_at_point(mouse: Vec2) -> Option<usize> {
    for (i, r) in [RESTORE, CANCEL, CLOSE].into_iter().enumerate() {
        if r.contains(mouse) {
            return Some(11 + i);
        }
    }
    (0..CHOICES)
        .find(|&index| choice_rect(index).contains(mouse))
        .map(choice_focus)
        .or_else(|| {
            (0..ROWS)
                .find(|&i| row_rect(i).contains(mouse))
                .map(row_focus)
        })
}

pub fn draw(look: Appearance, focus: usize) {
    let frame = frame();
    let mouse = frame.cursor();
    frame.paint(|| {
        frame.scrim(dialog_style::SCRIM);
        paint(look, focus, mouse);
    });
}

fn paint(look: Appearance, focus: usize, mouse: Vec2) {
    dialog_style::panel(OPTIONS);
    plate(
        Rect::new(OPTIONS.x + 1., OPTIONS.y + 1., OPTIONS.w - 2., 34.),
        5.,
        rgb(palette().bar),
    );
    words("Options", 169., 117., 16., rgb(palette().ink));
    words(
        "Preview changes · OK saves · Esc cancels",
        411.,
        117.,
        16.,
        rgb(palette().muted),
    );
    let theme = crate::themes::position(&look)
        .map_or_else(|| "Your own mix".to_owned(), crate::themes::name);
    let face_name = look.face.name();
    for (index, (heading, key, label)) in [
        ("Theme", "T", theme.as_str()),
        ("Table", "F2", look.table.label()),
        ("Card faces", "F3", face_name.as_str()),
        ("Card backs", "F4", look.back.label()),
    ]
    .into_iter()
    .enumerate()
    {
        let r = choice_rect(index);
        if choice_focus(index) == focus {
            plate(
                Rect::new(r.x - 2., r.y - 2., r.w + 4., r.h + 4.),
                8.,
                rgb(palette().button),
            );
        }
        plate(
            r,
            5.,
            rgb(if r.contains(mouse) {
                palette().selected
            } else {
                palette().surface
            }),
        );
        // A compact preview on the left, its name and shortcut on the right.
        let picture = Rect::new(r.x + 8., r.y + 20., 52., 72.);
        let face = |r| {
            let card = Card {
                suit: Suit::Hearts,
                rank: Rank::Seven,
            };
            face_themed(r, card, look.face);
        };
        match index {
            0 => {
                look.table.draw(picture);
                let card = Rect::new(picture.x + 5., picture.y + 6., 29., 40.);
                card_back_themed(card, look.back);
                face(card.offset(vec2(13., 20.)));
            }
            1 => look.table.draw(picture),
            2 => face(picture),
            _ => card_back_themed(picture, look.back),
        }
        let text_x = picture.right() + 8.;
        let fit = |text: &str, size: f32| {
            (size * (r.right() - text_x - 5.) / crate::art::text_width(text, size).max(1.))
                .min(size)
        };
        for (text, down, size, color) in [
            (heading, 32., 18., palette().ink),
            (label, 58., 16., palette().muted),
            (&format!("Pick · {key}"), 84., 14., palette().accent),
        ] {
            words(text, text_x, r.y + down, fit(text, size), rgb(color));
        }
    }
    for (title, x, y, w) in [
        ("Game behaviour", 168., 276., 322.),
        ("Accessibility", 168., 422., 322.),
        ("Mouse", 168., 502., 322.),
        ("Appearance", 514., 276., 318.),
        ("Next deal · Klondike", 514., 404., 318.),
        ("Card transfers", 514., 544., 318.),
    ] {
        words(title, x, y, 17., rgb(palette().accent));
        dialog_style::rule(x, y + 6., w);
    }
    let rows = [
        ("Reduced motion", look.reduced_motion, "M"),
        ("Confirm before abandoning a deal", look.confirm_abandon, ""),
        ("Show elapsed time", look.show_timer, ""),
        ("Show the no-moves notice", look.show_stuck, ""),
        ("Move safe cards to foundations", look.auto_move, ""),
        ("Highlight legal drop targets", look.drop_hints, ""),
        (
            "Right-click home",
            look.right_foundation.unwrap_or(false),
            "",
        ),
        ("Right-click tableau", look.right_tableau, ""),
        (
            "Double-click home",
            look.double_foundation.unwrap_or(false),
            "",
        ),
        ("Double-click tableau", look.double_tableau, ""),
        (
            "Auto: forced moves may reveal cards",
            look.forced_reveals,
            "",
        ),
        ("Click/tap to the only legal target", look.single, ""),
    ];
    for (i, (label, on, key)) in rows.into_iter().enumerate() {
        let r = row_rect(i);
        if focus == row_focus(i) {
            plate(
                Rect::new(r.x - 2., r.y - 2., r.w + 4., r.h + 4.),
                6.,
                rgb(palette().button),
            );
        }
        plate(
            Rect::new(r.x - 1., r.y - 1., r.w + 2., r.h + 2.),
            4.,
            rgb(palette().border),
        );
        plate(
            r,
            4.,
            rgb(if r.contains(mouse) {
                palette().selected
            } else {
                palette().surface
            }),
        );
        let boxr = Rect::new(r.x + 8., r.y + 2., 16., 16.);
        plate(boxr, 2., rgb(if on { palette().button } else { 0x8a96a5 }));
        if (i == 6 && look.right_foundation.is_none())
            || (i == 8 && look.double_foundation.is_none())
        {
            plate(boxr, 2., rgb(palette().button));
            draw_line(
                boxr.x + 3.,
                boxr.y + 8.,
                boxr.x + 13.,
                boxr.y + 8.,
                2.,
                WHITE,
            );
        } else if !on {
            plate(
                Rect::new(boxr.x + 1., boxr.y + 1., 14., 14.),
                1.,
                rgb(palette().surface),
            );
        } else {
            draw_line(
                boxr.x + 3.,
                boxr.y + 8.,
                boxr.x + 7.,
                boxr.y + 12.,
                2.,
                WHITE,
            );
            draw_line(
                boxr.x + 7.,
                boxr.y + 12.,
                boxr.x + 13.,
                boxr.y + 4.,
                2.,
                WHITE,
            );
        }
        let room = r.w - 34. - if key.is_empty() { 0. } else { 24. };
        let size = if (6..10).contains(&i) { 14. } else { 16. };
        words(
            label,
            r.x + 30.,
            r.y + 16.,
            (size * room / crate::art::text_width(label, size).max(1.)).min(size),
            rgb(palette().ink),
        );
        if !key.is_empty() {
            words(key, r.x + r.w - 22., r.y + 16., 15., rgb(palette().muted));
        }
    }
    for (group, title, labels, selected) in [
        (
            MODE,
            "Light or dark",
            &palette::Mode::ALL.map(palette::Mode::name)[..],
            look.mode as usize,
        ),
        (
            STYLE,
            "Window style",
            &palette::Style::ALL.map(palette::Style::name)[..],
            look.style as usize,
        ),
        (
            14,
            "Suit colours",
            &["Red / black", "Four colours"][..],
            usize::from(look.four_colour),
        ),
        (
            10,
            "Draw",
            &["Draw 1", "Draw 3"][..],
            usize::from(look.draw == solgame_core::DrawProfile::Three),
        ),
        (
            SCORING,
            "Score",
            &["Simple", "Standard", "Vegas"][..],
            score_index(look.scoring),
        ),
        (
            INPUT,
            "",
            &["Both", "Drag only", "Click only"][..],
            look.input as usize,
        ),
    ] {
        let r = segment(group, 0);
        words(
            title,
            r.x,
            r.y - SEGMENT_TITLE_GAP,
            SEGMENT_TITLE_SIZE,
            rgb(palette().ink),
        );
        for (i, label) in labels.iter().enumerate() {
            let r = segment(group, i);
            if focus == group && i == selected {
                dialog_style::focus_ring(r);
            }
            plate(
                r,
                4.,
                rgb(if i == selected {
                    palette().button
                } else {
                    palette().bar
                }),
            );
            centered(
                label,
                r.center().x,
                r.y + 16.,
                (15. * (r.w - 8.) / crate::art::text_width(label, 15.)).min(15.),
                if i == selected {
                    WHITE
                } else {
                    rgb(palette().ink)
                },
            );
        }
    }
    centered(
        "Dash = Klondike and FreeCell",
        474.,
        629.,
        14.,
        rgb(palette().muted),
    );
    for (i, (r, label)) in [
        (RESTORE, "Restore defaults"),
        (CANCEL, "Cancel"),
        (CLOSE, "OK"),
    ]
    .into_iter()
    .enumerate()
    {
        dialog_style::button(r, label, 17., r == CLOSE, focus == 11 + i, mouse);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_next_deal_and_appearance_segments_leave_font_and_focus_clearance() {
        let groups = [STYLE, 14, 10, SCORING, INPUT];
        let mut previous_bottom = choice_rect(2).bottom();
        for group in groups {
            let first = segment(group, 0);
            let title_top = first.y - SEGMENT_TITLE_GAP - SEGMENT_TITLE_SIZE;
            assert!(title_top >= previous_bottom + 2.);
            assert!(first.bottom() + 2. <= CLOSE.y);
            for index in 0..if group == SCORING { 3 } else { 2 } {
                assert_eq!(
                    segment_at_point(segment(group, index).center()),
                    Some((group, index))
                );
            }
            previous_bottom = first.bottom();
        }
    }

    #[test]
    fn keyboard_order_visits_every_control_once_and_both_ways() {
        let mut seen = [false; COUNT];
        let mut focus = 0;
        for _ in 0..COUNT {
            assert!(!seen[focus], "control {focus} visited twice");
            seen[focus] = true;
            focus = tab_step(focus, false);
        }
        assert_eq!(focus, 0);
        assert!(seen.iter().all(|&visited| visited));
        for id in 0..COUNT {
            assert_eq!(tab_step(tab_step(id, false), true), id);
        }
    }

    #[test]
    fn forced_reveals_is_a_distinct_keyboard_and_pointer_option() {
        let rect = row_rect(10);
        assert_eq!(row_focus(10), FORCED_REVEALS);
        assert_eq!(choice_at_point(rect.center()), Some(FORCED_REVEALS));
        for other in (0..10).map(row_rect).chain([RESTORE, CANCEL, CLOSE]) {
            assert!(!rect.overlaps(&other));
        }
    }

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
        for index in 0..CHOICES {
            let rect = choice_rect(index);
            assert_eq!(
                choice_at_point(vec2(rect.x + 2., rect.y + 2.)),
                Some(choice_focus(index))
            );
            assert!(!rect.overlaps(&CLOSE));
            assert!(!rect.overlaps(&row_rect(0)));
        }
        for i in 0..2 {
            let r = segment(14, i);
            assert_eq!(segment_at_point(r.center()), Some((14, i)));
            assert!(!r.overlaps(&segment(9, 0)) && !r.overlaps(&choice_rect(1)));
            assert!(!r.overlaps(&CLOSE) && !r.overlaps(&row_rect(0)));
        }
        for i in 0..ROWS {
            let row = row_rect(i);
            assert!(!row.overlaps(&CLOSE));
            assert_eq!(
                choice_at_point(vec2(row.x + 2., row.y + 2.)),
                Some(row_focus(i))
            );
            for j in 0..i {
                assert!(!row.overlaps(&row_rect(j)));
            }
        }
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    fn inside(panel: Rect, parts: &[Rect]) {
        for part in parts {
            assert!(
                panel.contains(part.point()) && panel.contains(part.point() + part.size()),
                "{part:?} leaves {panel:?}"
            );
        }
    }

    #[test]
    fn options_panel_and_every_control_fit_every_window_shape() {
        let mut parts = vec![RESTORE, CANCEL, CLOSE];
        parts.extend((0..CHOICES).map(choice_rect));
        parts.extend((0..ROWS).map(row_rect));
        for (group, n) in [
            (MODE, palette::Mode::ALL.len()),
            (STYLE, palette::Style::ALL.len()),
            (10, 2),
            (14, 2),
            (SCORING, SCORE_MODES.len()),
            (INPUT, 3),
        ] {
            parts.extend((0..n).map(|i| segment(group, i)));
        }
        inside(OPTIONS, &parts);
        parts.push(OPTIONS);
        crate::viewport::assert_modal_fits(
            |client| {
                crate::viewport::ModalFrame::at(client, OPTIONS.size(), OPTIONS.h, OPTIONS.point())
            },
            &parts,
        );
    }
}
