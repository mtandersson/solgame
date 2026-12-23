use crate::palette::{self, palette};
use crate::{
    appearance::{Appearance, InputStyle},
    art::{card_back_themed, centered, face_themed, plate, rgb, words},
    dialog_style,
};
use macroquad::prelude::*;
use solgame_core::{scoring::Mode as ScoringMode, Card, Rank, Suit};

pub const BUTTON: Rect = crate::chrome::Tool::Look.rect();
pub const CLOSE: Rect = Rect::new(728., 608., 104., 33.);
pub const CANCEL: Rect = Rect::new(608., 608., 104., 33.);
pub const RESTORE: Rect = Rect::new(168., 608., 172., 33.);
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
pub const MOTION: usize = 3;
/// The names of the pages, as one control.
pub const PAGES: usize = 25;
const CONFIRM: usize = 4;
const TIMER: usize = 5;
const STUCK: usize = 6;
const AUTO: usize = 7;
const DROP_HINTS: usize = 8;
const DRAW: usize = 10;
const SUITS: usize = 14;
const RIGHT_HOME: usize = 16;
const RIGHT_COLUMN: usize = 17;
const DOUBLE_HOME: usize = 18;
const DOUBLE_COLUMN: usize = 19;
pub const SCORE_MODES: [ScoringMode; 3] =
    [ScoringMode::None, ScoringMode::Standard, ScoringMode::Vegas];
pub fn score_index(mode: ScoringMode) -> usize {
    SCORE_MODES
        .iter()
        .position(|&available| available == mode)
        .expect("all scoring modes have an option")
}
/// When a click sends a card home: in the games that always did, in all or in none.
pub const HOMES: [Option<bool>; 3] = [None, Some(true), Some(false)];
fn home_index(value: Option<bool>) -> usize {
    HOMES.iter().position(|&home| home == value).unwrap_or(0)
}

/// Options has one page for each kind of setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Look,
    Play,
    Mouse,
}

impl Page {
    pub const ALL: [Self; 3] = [Self::Look, Self::Play, Self::Mouse];
    const fn name(self) -> &'static str {
        match self {
            Self::Look => "Look",
            Self::Play => "Play",
            Self::Mouse => "Mouse",
        }
    }
    pub fn change(self, back: bool) -> Self {
        Self::ALL[(self as usize + if back { 2 } else { 1 }) % 3]
    }
}

/// A setting with a name, what it does in plain words, and its choices.
struct Setting {
    id: usize,
    heading: Option<&'static str>,
    title: &'static str,
    about: &'static str,
    choices: &'static [&'static str],
    selected: usize,
}

const OFF_ON: &[&str] = &["Off", "On"];
const IN_GAMES: &[&str] = &["Klondike and FreeCell", "All games", "Never"];

fn setting(
    id: usize,
    title: &'static str,
    about: &'static str,
    choices: &'static [&'static str],
    selected: usize,
) -> Setting {
    Setting {
        id,
        heading: None,
        title,
        about,
        choices,
        selected,
    }
}

fn settings(page: Page, look: &Appearance) -> Vec<Setting> {
    let mut settings = usual_settings(page, look);
    if look.input == InputStyle::Drag {
        const CLICKS: [usize; 5] = [SINGLE, RIGHT_HOME, RIGHT_COLUMN, DOUBLE_HOME, DOUBLE_COLUMN];
        for setting in settings.iter_mut().filter(|one| CLICKS.contains(&one.id)) {
            setting.about = "Not in use, since you only drag cards.";
        }
    }
    settings
}

fn usual_settings(page: Page, look: &Appearance) -> Vec<Setting> {
    let switch = |id, title, about, on| setting(id, title, about, OFF_ON, usize::from(on));
    let under = |heading, setting| Setting {
        heading: Some(heading),
        ..setting
    };
    match page {
        Page::Look => vec![
            setting(
                MODE,
                "Light or dark",
                "System follows your computer.",
                &["System", "Light", "Dark"],
                look.mode as usize,
            ),
            setting(
                STYLE,
                "Window style",
                "Only the look of menus, windows and buttons.",
                &["Modern", "Classic"],
                look.style as usize,
            ),
            setting(
                SUITS,
                "Suit colours",
                "Four colours makes clubs green and diamonds blue.",
                &["Red and black", "Four colours"],
                usize::from(look.four_colour),
            ),
            switch(
                MOTION,
                "Reduced motion · M",
                "Cards move at once, with no gliding and no win animation.",
                look.reduced_motion,
            ),
        ],
        Page::Play => vec![
            switch(
                CONFIRM,
                "Ask before leaving a deal",
                "Asks first when another game would end the one you play.",
                look.confirm_abandon,
            ),
            switch(
                TIMER,
                "Show the time",
                "Shows below the table how long you have played.",
                look.show_timer,
            ),
            switch(
                STUCK,
                "Say when no moves are left",
                "A notice tells you that the deal cannot go on.",
                look.show_stuck,
            ),
            switch(
                AUTO,
                "Play safe cards for me",
                "Cards you no longer need go to the foundations by themselves.",
                look.auto_move,
            ),
            switch(
                FORCED_REVEALS,
                "Auto may uncover new cards",
                "Auto also makes the only possible move if it uncovers a card.",
                look.forced_reveals,
            ),
            under(
                "Klondike, from the next deal",
                setting(
                    DRAW,
                    "Cards from the stock",
                    "How many cards you turn over at a time.",
                    &["One", "Three"],
                    usize::from(look.draw == solgame_core::DrawProfile::Three),
                ),
            ),
            setting(
                SCORING,
                "Score",
                match look.scoring {
                    ScoringMode::None => "Five points for every card on a foundation.",
                    ScoringMode::Standard => "Points for good moves, minus points for time.",
                    ScoringMode::Vegas => "A deal costs 52, every card on a foundation gives 5.",
                },
                &["Simple", "Standard", "Vegas"],
                score_index(look.scoring),
            ),
        ],
        Page::Mouse => vec![
            setting(
                INPUT,
                "Moving cards",
                match look.input {
                    InputStyle::Both => {
                        "Drag a card to a pile, or click the card and then the pile."
                    }
                    InputStyle::Drag => "Hold the button down and drag the card to a pile.",
                    InputStyle::Click => "Click the card, then the pile it should go to.",
                },
                &["Drag or click", "Only drag", "Only click"],
                look.input as usize,
            ),
            switch(
                SINGLE,
                "Move with one click",
                "A clicked card moves at once if it fits in only one place.",
                look.single,
            ),
            switch(
                DROP_HINTS,
                "Show where a card fits",
                "Marks the piles that can take the card you are moving.",
                look.drop_hints,
            ),
            under(
                "Right-click a card to send it",
                setting(
                    RIGHT_HOME,
                    "to its foundation",
                    home_about(look.right_foundation),
                    IN_GAMES,
                    home_index(look.right_foundation),
                ),
            ),
            switch(
                RIGHT_COLUMN,
                "to another column",
                column_about(look.right_tableau, look.right_foundation),
                look.right_tableau,
            ),
            under(
                "Double-click a card to send it",
                setting(
                    DOUBLE_HOME,
                    "to its foundation",
                    home_about(look.double_foundation),
                    IN_GAMES,
                    home_index(look.double_foundation),
                ),
            ),
            switch(
                DOUBLE_COLUMN,
                "to another column",
                column_about(look.double_tableau, look.double_foundation),
                look.double_tableau,
            ),
        ],
    }
}

const fn home_about(home: Option<bool>) -> &'static str {
    match home {
        None => "Also in games that are much like them.",
        Some(true) => "In every game that has foundations.",
        Some(false) => "Does not send cards to a foundation.",
    }
}

const fn column_about(on: bool, home: Option<bool>) -> &'static str {
    match (on, home) {
        (false, _) => "Does not send cards to a column.",
        (true, Some(false)) => "The first column where it fits.",
        (true, _) => "The first where it fits, if it cannot go to a foundation.",
    }
}

/// Show a choice right away; `index` is its place among the choices.
pub fn set(look: &mut Appearance, id: usize, index: usize) {
    let on = index == 1;
    match id {
        MODE => look.mode = palette::Mode::ALL[index],
        STYLE => look.style = palette::Style::ALL[index],
        SUITS => look.four_colour = on,
        MOTION => look.reduced_motion = on,
        CONFIRM => look.confirm_abandon = on,
        TIMER => look.show_timer = on,
        STUCK => look.show_stuck = on,
        AUTO => look.auto_move = on,
        FORCED_REVEALS => look.forced_reveals = on,
        DRAW => {
            look.draw = [
                solgame_core::DrawProfile::One,
                solgame_core::DrawProfile::Three,
            ][index];
        }
        SCORING => look.scoring = SCORE_MODES[index],
        INPUT => look.input = InputStyle::ALL[index],
        SINGLE => look.single = on,
        DROP_HINTS => look.drop_hints = on,
        RIGHT_HOME => look.right_foundation = HOMES[index],
        DOUBLE_HOME => look.double_foundation = HOMES[index],
        RIGHT_COLUMN => look.right_tableau = on,
        DOUBLE_COLUMN => look.double_tableau = on,
        _ => (),
    }
}

/// Step a setting to its next choice, or back; `false` for other controls.
pub fn step(look: &mut Appearance, id: usize, back: bool) -> bool {
    let all = Page::ALL
        .into_iter()
        .flat_map(|page| settings(page, look))
        .find(|setting| setting.id == id);
    let Some(setting) = all else { return false };
    let count = setting.choices.len();
    let next = (setting.selected + if back { count - 1 } else { 1 }) % count;
    set(look, id, next);
    true
}

const LEFT: f32 = 168.;
const RIGHT: f32 = 832.;
const ROW: f32 = 46.;
const HEADING: f32 = 32.;

/// Where the settings of a page go, in the same order.
fn rows(page: Page, settings: &[Setting]) -> Vec<Rect> {
    let mut y = if page == Page::Look { 324. } else { 186. };
    let mut rows = Vec::new();
    for setting in settings {
        if setting.heading.is_some() {
            y += HEADING;
        }
        rows.push(Rect::new(LEFT, y, RIGHT - LEFT, ROW));
        y += ROW;
    }
    rows
}

/// The choices of a setting, side by side at the right of its row.
fn choices(row: Rect, setting: &Setting) -> Vec<Rect> {
    let width = |choice: &str| 26. + 7.4 * choice.len() as f32;
    let all: f32 = setting.choices.iter().map(|choice| width(choice)).sum();
    let mut x = row.right() - all;
    setting
        .choices
        .iter()
        .map(|choice| {
            let r = Rect::new(x, row.y + 9., width(choice) - 3., 26.);
            x += width(choice);
            r
        })
        .collect()
}

fn page_tab(index: usize) -> Rect {
    Rect::new(LEFT + 112. * index as f32, 134., 104., 32.)
}

/// What a click in the panel does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Page(Page),
    /// A choice of a setting, by its place.
    Choice(usize, usize),
    /// A preview or a button.
    Control(usize),
}

/// What is under the pointer, read in this panel's own coordinates.
pub fn target(page: Page, look: &Appearance) -> Option<Target> {
    target_at(page, look, cursor())
}

fn target_at(page: Page, look: &Appearance, mouse: Vec2) -> Option<Target> {
    for (i, r) in [RESTORE, CANCEL, CLOSE].into_iter().enumerate() {
        if r.contains(mouse) {
            return Some(Target::Control(11 + i));
        }
    }
    if let Some(i) = (0..Page::ALL.len()).find(|&i| page_tab(i).contains(mouse)) {
        return Some(Target::Page(Page::ALL[i]));
    }
    if page == Page::Look {
        let preview = (0..CHOICES).find(|&index| choice_rect(index).contains(mouse));
        if let Some(index) = preview {
            return Some(Target::Control(choice_focus(index)));
        }
    }
    let settings = settings(page, look);
    let row = rows(page, &settings)
        .into_iter()
        .zip(&settings)
        .find(|(row, _)| row.contains(mouse));
    let (row, setting) = row?;
    choices(row, setting)
        .iter()
        .position(|r| r.contains(mouse))
        // The words beside a switch turn it over as well.
        .or((setting.choices == OFF_ON).then_some(1 - setting.selected.min(1)))
        .map(|index| Target::Choice(setting.id, index))
}

/// Keyboard order on a page: its name, the previews, the settings from the top
/// and the buttons.
fn tab_order(page: Page) -> Vec<usize> {
    let previews = if page == Page::Look { CHOICES } else { 0 };
    let settings = settings(page, &Appearance::default());
    std::iter::once(PAGES)
        .chain((0..previews).map(choice_focus))
        .chain(settings.iter().map(|setting| setting.id))
        .chain([11, 12, 13])
        .collect()
}

/// The control after (or before) `focus` in keyboard order.
pub fn tab_step(page: Page, focus: usize, back: bool) -> usize {
    let order = tab_order(page);
    let last = order.len() - 1;
    // A stale focus starts the order over rather than skipping a control.
    let Some(at) = order.iter().position(|&id| id == focus) else {
        return order[if back { last } else { 0 }];
    };
    order[(at + if back { last } else { 1 }) % order.len()]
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
    Rect::new(168. + 169. * index as f32, 180., 157., 112.)
}

const fn choice_focus(index: usize) -> usize {
    if index == 0 {
        THEME
    } else {
        index - 1
    }
}

pub fn draw(look: Appearance, page: Page, focus: usize) {
    let frame = frame();
    let mouse = frame.cursor();
    frame.paint(|| {
        frame.scrim(dialog_style::SCRIM);
        paint(look, page, focus, mouse);
    });
}

fn paint(look: Appearance, page: Page, focus: usize, mouse: Vec2) {
    dialog_style::panel(OPTIONS);
    plate(
        Rect::new(OPTIONS.x + 1., OPTIONS.y + 1., OPTIONS.w - 2., 34.),
        5.,
        rgb(palette().bar),
    );
    words("Options", 169., 117., 16., rgb(palette().ink));
    words(
        "Changes show at once · OK saves · Esc cancels",
        456.,
        117.,
        16.,
        rgb(palette().muted),
    );
    paint_pages(page, focus, mouse);
    if page == Page::Look {
        paint_previews(look, focus, mouse);
        words(
            "A theme sets the table, card faces, card backs and window style in one go.",
            LEFT,
            313.,
            14.,
            rgb(palette().muted),
        );
    }
    let settings = settings(page, &look);
    for (row, setting) in rows(page, &settings).into_iter().zip(&settings) {
        paint_setting(row, setting, focus == setting.id, mouse);
    }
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

fn paint_pages(page: Page, focus: usize, mouse: Vec2) {
    dialog_style::rule(LEFT, 170., RIGHT - LEFT);
    for (i, one) in Page::ALL.into_iter().enumerate() {
        let (r, on) = (page_tab(i), one == page);
        if on && focus == PAGES {
            dialog_style::focus_ring(r);
        }
        if r.contains(mouse) && !on {
            plate(r, 4., rgb(palette().selected));
        }
        let ink = if on { palette().accent } else { palette().ink };
        centered(one.name(), r.center().x, r.y + 22., 18., rgb(ink));
        if on {
            draw_rectangle(r.x, 168., r.w, 3., rgb(palette().accent));
        }
    }
}

fn paint_setting(row: Rect, setting: &Setting, focused: bool, mouse: Vec2) {
    if let Some(heading) = setting.heading {
        words(heading, row.x, row.y - 8., 17., rgb(palette().accent));
        dialog_style::rule(row.x, row.y - 1., row.w);
    }
    let choices = choices(row, setting);
    let room = choices[0].x - row.x - 14.;
    let fit = |text: &str, size: f32| {
        (size * room / crate::art::text_width(text, size).max(1.)).min(size)
    };
    let lines = [
        (setting.title, 19., 16., palette().ink),
        (setting.about, 37., 13., palette().muted),
    ];
    for (text, down, size, color) in lines {
        words(text, row.x, row.y + down, fit(text, size), rgb(color));
    }
    for (i, (r, label)) in choices.into_iter().zip(setting.choices).enumerate() {
        let on = i == setting.selected;
        if focused && on {
            dialog_style::focus_ring(r);
        }
        // Under the pointer it must not look like the choice in use.
        let fill = match (on, r.contains(mouse)) {
            (true, _) => palette().button,
            (_, true) => palette().selected,
            _ => palette().bar,
        };
        plate(r, 4., rgb(fill));
        let ink = if on { 0xffffff } else { palette().ink };
        centered(label, r.center().x, r.y + 18., 15., rgb(ink));
    }
}

fn paint_previews(look: Appearance, focus: usize, mouse: Vec2) {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_settings() -> Vec<Setting> {
        let look = Appearance::default();
        let pages = Page::ALL.into_iter();
        pages.flat_map(|page| settings(page, &look)).collect()
    }

    #[test]
    fn every_choice_can_be_set_and_is_then_shown_as_selected() {
        for setting in all_settings() {
            let mut look = Appearance::default();
            let shown = |look: &Appearance| {
                let pages = Page::ALL.into_iter();
                let mut all = pages.flat_map(|page| settings(page, look));
                all.find(|one| one.id == setting.id).unwrap().selected
            };
            for index in 0..setting.choices.len() {
                set(&mut look, setting.id, index);
                assert_eq!(shown(&look), index, "{}", setting.title);
                assert!(step(&mut look, setting.id, false));
                assert_eq!(shown(&look), (index + 1) % setting.choices.len());
                assert!(step(&mut look, setting.id, true));
                assert_eq!(shown(&look), index);
            }
        }
        assert!(!step(&mut Appearance::default(), THEME, false));
    }

    #[test]
    fn keyboard_order_visits_every_control_once_and_both_ways() {
        let mut seen = std::collections::HashSet::new();
        for page in Page::ALL {
            let order = tab_order(page);
            for (at, &id) in order.iter().enumerate() {
                let shared = matches!(id, PAGES | 11..=13);
                assert!(seen.insert(id) || shared, "control {id} twice");
                let next = order[(at + 1) % order.len()];
                assert_eq!(tab_step(page, id, false), next);
                assert_eq!(tab_step(page, next, true), id);
            }
        }
        // The previews, all settings, three buttons and the pages.
        assert_eq!(seen.len(), CHOICES + all_settings().len() + 4);
        assert_eq!(seen.len(), PAGES + 1);
    }

    #[test]
    fn everything_fits_every_window_shape_and_answers_the_pointer() {
        for page in Page::ALL {
            // The names of the longest choices decide the widths.
            let look = Appearance::default();
            let settings = settings(page, &look);
            let mut parts = vec![RESTORE, CANCEL, CLOSE];
            parts.extend((0..Page::ALL.len()).map(page_tab));
            if page == Page::Look {
                parts.extend((0..CHOICES).map(choice_rect));
            }
            let mut targets = Vec::new();
            for (row, setting) in rows(page, &settings).into_iter().zip(&settings) {
                assert!(row.bottom() <= CLOSE.y - 6.);
                for (i, r) in choices(row, setting).into_iter().enumerate() {
                    assert!(r.x > row.x + 300. && row.contains(r.point() + r.size() - 1.));
                    targets.push((r, Target::Choice(setting.id, i)));
                }
            }
            for (i, one) in Page::ALL.into_iter().enumerate() {
                targets.push((page_tab(i), Target::Page(one)));
            }
            for (i, r) in [RESTORE, CANCEL, CLOSE].into_iter().enumerate() {
                targets.push((r, Target::Control(11 + i)));
            }
            for (r, target) in &targets {
                assert_eq!(target_at(page, &look, r.center()), Some(*target));
            }
            parts.extend(targets.iter().map(|(r, _)| *r).take(targets.len() - 6));
            for (i, part) in parts.iter().enumerate() {
                assert!(OPTIONS.contains(part.point()));
                assert!(OPTIONS.contains(part.point() + part.size()));
                assert!(parts[..i].iter().all(|other| !part.overlaps(other)));
            }
            parts.push(OPTIONS);
            crate::viewport::assert_modal_fits(
                |client| {
                    crate::viewport::ModalFrame::at(
                        client,
                        OPTIONS.size(),
                        OPTIONS.h,
                        OPTIONS.point(),
                    )
                },
                &parts,
            );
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
}
