use crate::palette::palette;
use crate::{
    appearance::Appearance,
    art::{card_back_themed, centered, face_themed, plate, rgb, words, BackTheme, FaceTheme},
};
use macroquad::prelude::*;
use solgame_core::{scoring::Mode as ScoringMode, Card, Rank, Suit};

pub const BUTTON: Rect = crate::chrome::Tool::Look.rect();
pub const CLOSE: Rect = Rect::new(728., 608., 104., 33.);
pub const CANCEL: Rect = Rect::new(608., 608., 104., 33.);
pub const RESTORE: Rect = Rect::new(168., 608., 172., 33.);
pub const COUNT: usize = 23;
pub const INPUT: usize = 21;
pub const SINGLE: usize = 22;

/// Options panel and the nested card picker (#576): each is centred in the
/// window at its design size and shrinks to fit a small one, with paint and
/// hit-testing sharing one pointer mapping.
const OPTIONS: Rect = Rect::new(152., 93., 696., 557.);
const PICKER: Rect = Rect::new(152., 75., 696., 570.);

fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::for_window(OPTIONS.size(), OPTIONS.h, OPTIONS.point())
}

fn inset(r: Rect) -> Rect {
    Rect::new(r.x + 1., r.y + 1., r.w - 2., r.h - 2.)
}

fn picker_frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::for_window(PICKER.size(), PICKER.h, PICKER.point())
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
    } else if matches!(group, 9 | SCORING) {
        68.
    } else {
        120.
    };
    Rect::new(
        514. + width * i as f32,
        match group {
            9 => 307.,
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
        (9, 4),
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

/// Keyboard order: the three previews, then each group top to bottom, left
/// column then right column, then the buttons.
const TAB_ORDER: [usize; COUNT] = [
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
    9,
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

fn choice_rect(index: usize) -> Rect {
    Rect::new(168. + 226. * index as f32, 140., 212., 112.)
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
    (0..3)
        .find(|&index| choice_rect(index).contains(mouse))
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
        frame.scrim(Color::new(0.03, 0.06, 0.04, 0.83));
        paint(look, focus, mouse);
    });
}

fn paint(look: Appearance, focus: usize, mouse: Vec2) {
    plate(OPTIONS, 6., rgb(palette().border));
    plate(inset(OPTIONS), 5., rgb(palette().surface));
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
    let faces = look.face.label();
    let backs = match look.back {
        BackTheme::Lattice => "Lattice",
        BackTheme::Crown => "Palace crown",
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
        if index == focus {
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
        if index == 0 {
            look.table.draw(Rect::new(r.x + 10., r.y + 18., 76., 76.));
        } else {
            let card = Rect::new(r.x + 14., r.y + 10., 68., 92.);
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
        let text_x = r.x + 96.;
        words(heading, text_x, r.y + 30., 19., rgb(palette().ink));
        let fit = |text: &str, size: f32| {
            (size * (r.right() - text_x - 6.) / crate::art::text_width(text, size).max(1.))
                .min(size)
        };
        words(
            label,
            text_x,
            r.y + 58.,
            fit(label, 16.),
            rgb(palette().muted),
        );
        let hint = if index == 1 {
            format!("Pick · {key} cycles")
        } else {
            format!("Change · {key}")
        };
        words(
            &hint,
            text_x,
            r.y + 86.,
            fit(&hint, 14.),
            rgb(palette().accent),
        );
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
        draw_line(x, y + 6., x + w, y + 6., 1., rgb(palette().border));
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
            9,
            "Window style",
            &["Light", "Classic", "Dark"][..],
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
            &["None", "Standard", "Vegas"][..],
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
                frame_focus(r);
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
        if focus == 11 + i {
            frame_focus(r);
        }
        plate(
            r,
            4.,
            rgb(if r.contains(mouse) || r == CLOSE {
                palette().button
            } else {
                palette().bar
            }),
        );
        centered(
            label,
            r.center().x,
            r.y + 22.,
            17.,
            if r.contains(mouse) || r == CLOSE {
                WHITE
            } else {
                rgb(palette().ink)
            },
        );
    }
}
fn frame_focus(r: Rect) {
    draw_rectangle_lines(
        r.x - 3.,
        r.y - 3.,
        r.w + 6.,
        r.h + 6.,
        2.,
        rgb(palette().accent),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_next_deal_and_appearance_segments_leave_font_and_focus_clearance() {
        let groups = [9, 14, 10, SCORING, INPUT];
        let mut previous_bottom = choice_rect(2).bottom();
        for group in groups {
            let first = segment(group, 0);
            let title_top = first.y - SEGMENT_TITLE_GAP - SEGMENT_TITLE_SIZE;
            assert!(title_top >= previous_bottom + 2.);
            assert!(first.bottom() + 2. <= CLOSE.y);
            for index in 0..if matches!(group, 9 | SCORING) { 3 } else { 2 } {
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
        assert_eq!(COUNT - 1, SINGLE);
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
        for index in 0..3 {
            let rect = choice_rect(index);
            assert_eq!(choice_at_point(vec2(rect.x + 2., rect.y + 2.)), Some(index));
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

/// Dedicated modal layer within Appearance. Changing focus previews a deck;
/// only Accept mutates/persists preferences in the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FacePicker {
    selected: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FacePickerAction {
    KeepOpen,
    Cancel,
    Accept(FaceTheme),
}

const DECK_BACK: Rect = Rect::new(168., 586., 152., 39.);
const DECK_APPLY: Rect = Rect::new(661., 586., 169., 39.);

fn deck_slot(index: usize) -> Rect {
    Rect::new(
        169. + (index % 4) as f32 * 168.,
        435. + (index / 4) as f32 * 57.,
        157.,
        47.,
    )
}

/// The same six cards for every deck so decks compare directly: an Ace, a
/// number card, three courts and all four suits.
const SAMPLE: [Card; 6] = [
    Card {
        suit: Suit::Spades,
        rank: Rank::Ace,
    },
    Card {
        suit: Suit::Diamonds,
        rank: Rank::Five,
    },
    Card {
        suit: Suit::Clubs,
        rank: Rank::Ten,
    },
    Card {
        suit: Suit::Hearts,
        rank: Rank::Jack,
    },
    Card {
        suit: Suit::Spades,
        rank: Rank::Queen,
    },
    Card {
        suit: Suit::Diamonds,
        rank: Rank::King,
    },
];
const PREVIEW: Rect = Rect::new(169., 175., 662., 239.);
const SAMPLE_W: f32 = 92.;
#[cfg(test)]
const MIN_LEGIBLE_W: f32 = 90.;
const SAMPLE_H: f32 = 128.; // 92 x 128 keeps the 96 x 134 card shape on whole pixels
const SAMPLE_GAP: f32 = 14.;

const SAMPLE_RECTS: [Rect; 6] = {
    let total = 6. * SAMPLE_W + 5. * SAMPLE_GAP;
    let left = PREVIEW.x + (PREVIEW.w - total) / 2.;
    let top = PREVIEW.y + (PREVIEW.h - SAMPLE_H) / 2.;
    let mut rects = [Rect::new(0., 0., 0., 0.); 6];
    let mut i = 0;
    while i < 6 {
        rects[i] = Rect::new(
            left + i as f32 * (SAMPLE_W + SAMPLE_GAP),
            top,
            SAMPLE_W,
            SAMPLE_H,
        );
        i += 1;
    }
    rects
};

impl FacePicker {
    pub fn new(theme: FaceTheme) -> Self {
        Self {
            selected: theme.index(),
        }
    }

    fn point(&mut self, mouse: Vec2) -> FacePickerAction {
        if DECK_BACK.contains(mouse) {
            return FacePickerAction::Cancel;
        }
        if DECK_APPLY.contains(mouse) {
            return FacePickerAction::Accept(FaceTheme::ALL[self.selected]);
        }
        if let Some(index) =
            (0..FaceTheme::ALL.len()).find(|&index| deck_slot(index).contains(mouse))
        {
            self.selected = index;
        }
        FacePickerAction::KeepOpen
    }

    fn navigate(&mut self, x: isize, y: isize) {
        let row = (self.selected / 4).saturating_add_signed(y).min(1);
        let col = (self.selected % 4).saturating_add_signed(x).min(3);
        self.selected = 4 * row + col;
    }

    pub fn input(&mut self, click: bool) -> FacePickerAction {
        let mouse = picker_frame().cursor();
        use KeyCode::*;
        if is_key_pressed(Escape) {
            return FacePickerAction::Cancel;
        }
        if is_key_pressed(Enter) {
            return FacePickerAction::Accept(FaceTheme::ALL[self.selected]);
        }
        if click {
            return self.point(mouse);
        }
        let x = is_key_pressed(Right) as isize - is_key_pressed(Left) as isize;
        let y = is_key_pressed(Down) as isize - is_key_pressed(Up) as isize;
        self.navigate(x, y);
        FacePickerAction::KeepOpen
    }

    pub fn draw(self, look: Appearance) {
        let frame = picker_frame();
        let mouse = frame.cursor();
        frame.paint(|| {
            frame.scrim(Color::new(0.03, 0.06, 0.04, 0.83));
            self.paint(look, mouse);
        });
    }

    fn paint(self, look: Appearance, mouse: Vec2) {
        plate(PICKER, 7., rgb(palette().surface));
        words("Choose card faces", 170., 121., 31., rgb(palette().ink));
        words(
            "Arrow keys or click to preview · Enter to apply · Esc to go back",
            170.,
            153.,
            17.,
            rgb(palette().muted),
        );
        let theme = FaceTheme::ALL[self.selected];
        let field = PREVIEW;
        look.table.draw(field);
        for (rect, card) in SAMPLE_RECTS.into_iter().zip(SAMPLE) {
            face_themed(rect, card, theme);
        }
        for (index, option) in FaceTheme::ALL.into_iter().enumerate() {
            let r = deck_slot(index);
            let selected = index == self.selected;
            plate(
                r,
                5.,
                rgb(if selected {
                    palette().button
                } else if r.contains(mouse) {
                    palette().selected
                } else {
                    palette().bar
                }),
            );
            centered(
                option.label(),
                r.center().x,
                r.center().y + 8.,
                23.,
                rgb(if selected { 0xFFFFFF } else { palette().ink }),
            );
        }
        for (rect, label) in [(DECK_BACK, "Back"), (DECK_APPLY, "Use deck")] {
            if rect.contains(mouse) {
                frame_focus(rect);
            }
            plate(rect, 5., rgb(palette().button));
            centered(label, rect.center().x, rect.center().y + 8., 23., WHITE);
        }
    }
}

#[cfg(test)]
mod face_picker_tests {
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
        parts.extend((0..3).map(choice_rect));
        parts.extend((0..ROWS).map(row_rect));
        for (group, n) in [
            (9, 4),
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

    #[test]
    fn card_picker_and_every_control_fit_every_window_shape() {
        let mut parts = vec![DECK_BACK, DECK_APPLY, PREVIEW];
        parts.extend((0..FaceTheme::ALL.len()).map(deck_slot));
        parts.extend(SAMPLE_RECTS);
        inside(PICKER, &parts);
        parts.push(PICKER);
        crate::viewport::assert_modal_fits(
            |client| {
                crate::viewport::ModalFrame::at(client, PICKER.size(), PICKER.h, PICKER.point())
            },
            &parts,
        );
    }

    #[test]
    fn previews_choose_no_live_theme_until_accept_and_targets_do_not_overlap() {
        let mut picker = FacePicker::new(FaceTheme::Classic);
        picker.navigate(1, 1);
        assert_eq!(FaceTheme::ALL[picker.selected], FaceTheme::Ornamental);
        assert_eq!(
            picker.point(deck_slot(7).center()),
            FacePickerAction::KeepOpen
        );
        assert_eq!(picker.point(DECK_BACK.center()), FacePickerAction::Cancel);
        assert_eq!(
            picker.point(DECK_APPLY.center()),
            FacePickerAction::Accept(FaceTheme::Cartoon)
        );
        for n in 0..FaceTheme::ALL.len() {
            let r = deck_slot(n);
            assert!(!r.overlaps(&DECK_BACK) && !r.overlaps(&DECK_APPLY));
            for other in n + 1..FaceTheme::ALL.len() {
                assert!(!r.overlaps(&deck_slot(other)));
            }
        }
    }

    #[test]
    fn sample_row_covers_every_suit_inside_the_preview_and_clear_of_the_controls() {
        use std::collections::HashSet;
        let suits: HashSet<_> = SAMPLE.iter().map(|c| c.suit).collect();
        assert_eq!(suits.len(), 4);
        assert!(SAMPLE.iter().any(|c| c.rank == Rank::Ace));
        assert!(SAMPLE.iter().any(|c| c.rank == Rank::Queen));
        assert!(SAMPLE
            .iter()
            .any(|c| (Rank::Two..=Rank::Ten).contains(&c.rank)));
        for (i, r) in SAMPLE_RECTS.iter().enumerate() {
            assert!(r.x >= PREVIEW.x && r.right() <= PREVIEW.right());
            assert!(r.y >= PREVIEW.y && r.bottom() <= PREVIEW.bottom());
            assert!(SAMPLE_RECTS[i + 1..].iter().all(|o| !r.overlaps(o)));
            assert!(r.w >= MIN_LEGIBLE_W, "rank and suit stay legible");
            for n in 0..FaceTheme::ALL.len() {
                assert!(!r.overlaps(&deck_slot(n)));
            }
            assert!(!r.overlaps(&DECK_BACK) && !r.overlaps(&DECK_APPLY));
        }
    }
}
