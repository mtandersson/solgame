use crate::palette::{self, palette};
use crate::screen_reader::scene;
use crate::toolkit::*;
use crate::{
    appearance::{Appearance, InputStyle},
    art::{card_back_themed, centered, face_themed, nearly_fitted, plate, rgb, words},
    dialog_style,
};
use solgame_core::{scoring::Mode as ScoringMode, Card, Rank, Suit};

pub const BUTTON: Rect = crate::chrome::Tool::Look.rect();
pub const CLOSE: Rect = Rect::new(850., 625., 104., 33.);
pub const CANCEL: Rect = Rect::new(730., 625., 104., 33.);
pub const RESTORE: Rect = Rect::new(214., 625., 172., 33.);
const CHOICES: usize = 4;
pub const STYLE: usize = 9;
pub const INPUT: usize = 21;
pub const SINGLE: usize = 22;
pub const MODE: usize = 23;
pub const THEME: usize = 24;

/// The panel (#576) is centred in the window at its design size and shrinks to fit a small one, with paint and
/// hit-testing sharing one pointer mapping.
const OPTIONS: Rect = Rect::new(30., 28., 940., 640.);
/// What the setting at hand does, as a moving picture and in words.
const SHOWN: Rect = Rect::new(214., 450., 740., 162.);
const PICTURE: Rect = Rect::new(214., 450., 330., 162.);

fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::around(OPTIONS)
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
pub const CONFIRM: usize = 4;
pub const TIMER: usize = 5;
pub const STUCK: usize = 6;
pub const AUTO: usize = 7;
pub const DROP_HINTS: usize = 8;
pub const DRAW: usize = 10;
pub const SUITS: usize = 14;
pub const RIGHT_HOME: usize = 16;
pub const RIGHT_COLUMN: usize = 17;
pub const DOUBLE_HOME: usize = 18;
pub const DOUBLE_COLUMN: usize = 19;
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
    Game,
    Mouse,
    Access,
}

impl Page {
    pub const ALL: [Self; 4] = [Self::Look, Self::Game, Self::Mouse, Self::Access];
    const fn name(self) -> &'static str {
        match self {
            Self::Look => "Appearance",
            Self::Game => "Game",
            Self::Mouse => "Mouse",
            Self::Access => "Accessibility",
        }
    }
    pub fn change(self, back: bool) -> Self {
        let count = Self::ALL.len();
        Self::ALL[(self as usize + if back { count - 1 } else { 1 }) % count]
    }
    /// The page that has the control `id`.
    pub fn of(id: usize) -> Self {
        let look = Appearance::default();
        Self::ALL
            .into_iter()
            .find(|&page| settings(page, &look).iter().any(|one| one.id == id))
            .unwrap_or_default()
    }
}

/// A setting with a name, what it is about, its choices and what each does.
struct Setting {
    id: usize,
    heading: Option<&'static str>,
    title: &'static str,
    about: &'static str,
    choices: &'static [&'static str],
    says: &'static [&'static str],
    selected: usize,
    /// Another setting makes this one do nothing.
    unused: bool,
}

const OFF_ON: &[&str] = &["Off", "On"];
const IN_GAMES: &[&str] = &["Klondike and FreeCell", "All games", "Never"];
const HOME_SAYS: &[&str] = &[
    "In Klondike, FreeCell and games much like them, the card goes to its foundation. In other games nothing happens.",
    "The card goes to its foundation in every game that has foundations.",
    "The card does not go to a foundation.",
];
const COLUMN_SAYS: &[&str] = &[
    "The card does not go to another column.",
    "The card goes to the first column where it fits. If it can also go to a foundation and that is on, the foundation comes first.",
];

const UNUSED: &str = "Not in use, since you only drag cards.";

fn settings(page: Page, look: &Appearance) -> Vec<Setting> {
    let mut settings = usual_settings(page, look);
    if look.input == InputStyle::Drag {
        const CLICKS: [usize; 5] = [SINGLE, RIGHT_HOME, RIGHT_COLUMN, DOUBLE_HOME, DOUBLE_COLUMN];
        for setting in settings.iter_mut().filter(|one| CLICKS.contains(&one.id)) {
            setting.about = UNUSED;
            setting.unused = true;
        }
    }
    settings
}

fn usual_settings(page: Page, look: &Appearance) -> Vec<Setting> {
    let choice = |id, title, about, choices, says, selected| Setting {
        id,
        heading: None,
        title,
        about,
        choices,
        says,
        selected,
        unused: false,
    };
    let switch =
        |id, title, about, says, on| choice(id, title, about, OFF_ON, says, usize::from(on));
    let under = |heading, setting| Setting {
        heading: Some(heading),
        ..setting
    };
    let home = |id, value| {
        let about = "The pile where its suit is built up.";
        choice(
            id,
            "to its foundation",
            about,
            IN_GAMES,
            HOME_SAYS,
            home_index(value),
        )
    };
    let column = |id, on| {
        let about = "The first column where it fits.";
        switch(id, "to another column", about, COLUMN_SAYS, on)
    };
    match page {
        Page::Look => vec![
            choice(
                MODE,
                "Light or dark",
                "For windows and the table.",
                &["System", "Light", "Dark"],
                &[
                    "Follows your computer, and changes when it does.",
                    "Always light windows and a light table.",
                    "Always dark windows and a dark table.",
                ],
                look.visual.mode as usize,
            ),
            choice(
                STYLE,
                "Window style",
                "Only menus, windows and buttons, not the cards.",
                &["Modern", "Classic"],
                &[
                    "Cool colours with blue buttons.",
                    "Warm colours with green buttons.",
                ],
                look.visual.style as usize,
            ),
            choice(
                SUITS,
                "Suit colours",
                "Makes the suits easier to tell apart.",
                &["Red and black", "Four colours"],
                &[
                    "Hearts and diamonds are red, spades and clubs are black.",
                    "Clubs are green and diamonds are blue.",
                ],
                usize::from(look.four_colour),
            ),
        ],
        Page::Game => vec![
            switch(
                CONFIRM,
                "Ask before leaving a deal",
                "When another game would end the one you play.",
                &[
                    "A new game starts at once.",
                    "Solgame asks first, so that a slip does not end your deal.",
                ],
                look.confirm_abandon,
            ),
            switch(
                TIMER,
                "Show the time",
                "How long you have played, below the table.",
                &[
                    "The time is not shown.",
                    "The time is shown in the bar below the table.",
                ],
                look.show_timer,
            ),
            choice(
                STUCK,
                "Say when the deal is over",
                "So that you do not play on for nothing.",
                &["Never", "No moves left", "Can't be won"],
                &[
                    "Nothing is said. You find out yourself.",
                    "A notice tells you when there is nothing left to move.",
                    "Also tells you when no order of the cards you have not seen can be won. Past deals are marked if this was on.",
                ],
                usize::from(look.show_stuck) + usize::from(look.show_stuck && look.warn_lost),
            ),
            switch(
                AUTO,
                "Play safe cards for me",
                "The same as Auto in the toolbar.",
                &[
                    "You move every card yourself.",
                    "Cards that you no longer need on the table go to the foundations by themselves.",
                ],
                look.auto_move,
            ),
            switch(
                FORCED_REVEALS,
                "Auto may uncover new cards",
                "Only when a single move is possible.",
                &[
                    "Auto stops before a move that uncovers a new card.",
                    "Auto makes the only possible move, also when it uncovers a new card.",
                ],
                look.forced_reveals,
            ),
            under(
                "Klondike, from the next deal",
                choice(
                    DRAW,
                    "Cards from the stock",
                    "How many you turn over at a time.",
                    &["One", "Three"],
                    &[
                        "You turn one card at a time. This is easier.",
                        "You turn three cards at a time and can only play the top one.",
                    ],
                    usize::from(look.draw == solgame_core::DrawProfile::Three),
                ),
            ),
            choice(
                SCORING,
                "Score",
                "How points are counted.",
                &["Simple", "Standard", "Vegas"],
                &[
                    "Five points for every card on a foundation.",
                    "Points for good moves. Time and extra rounds through the stock cost points.",
                    "Every deal costs 52 and every card on a foundation gives 5. The stock runs out after one round, or three if you turn three cards.",
                ],
                score_index(look.scoring),
            ),
        ],
        Page::Mouse => vec![
            choice(
                INPUT,
                "Moving cards",
                "How you move a card to another pile.",
                &["Drag or click", "Only drag", "Only click"],
                &[
                    "Drag the card to a pile, or click the card and then the pile.",
                    "Hold the button down and drag the card to a pile. Clicks do not move cards.",
                    "Click the card, then the pile it should go to.",
                ],
                look.input as usize,
            ),
            switch(
                SINGLE,
                "Move with one click",
                "When a card fits in only one place.",
                &[
                    "A click only picks the card. Click the pile to move it.",
                    "A click moves the card at once if it fits in only one place.",
                ],
                look.single,
            ),
            under("Right-click a card to send it", home(RIGHT_HOME, look.right_foundation)),
            column(RIGHT_COLUMN, look.right_tableau),
            under("Double-click a card to send it", home(DOUBLE_HOME, look.double_foundation)),
            column(DOUBLE_COLUMN, look.double_tableau),
        ],
        Page::Access => vec![
            switch(
                MOTION,
                "Reduced motion · M",
                "For those who are disturbed by movement.",
                &[
                    "Cards glide to their place, and a win is celebrated.",
                    "Cards are in their place at once, and there is no win animation.",
                ],
                look.reduced_motion,
            ),
            switch(
                DROP_HINTS,
                "Show where a card fits",
                "While you move a card.",
                &[
                    "The piles look as usual.",
                    "The piles that can take the card you are moving get a frame.",
                ],
                look.drop_hints,
            ),
        ],
    }
}

/// Show a choice right away; `index` is its place among the choices.
pub fn set(look: &mut Appearance, id: usize, index: usize) {
    let on = index == 1;
    match id {
        MODE => look.visual.mode = palette::Mode::ALL[index],
        STYLE => look.visual.style = palette::Style::ALL[index],
        SUITS => look.four_colour = on,
        MOTION => look.reduced_motion = on,
        CONFIRM => look.confirm_abandon = on,
        TIMER => look.show_timer = on,
        STUCK => (look.show_stuck, look.warn_lost) = (index > 0, index == 2),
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

const LEFT: f32 = 214.;
const RIGHT: f32 = 954.;
const ROW: f32 = 46.;
const HEADING: f32 = 32.;

/// Where the settings of a page go, in the same order.
fn rows(page: Page, settings: &[Setting]) -> Vec<Rect> {
    let mut y = if page == Page::Look { 256. } else { 74. };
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
    Rect::new(40., 76. + 44. * index as f32, 148., 38.)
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
    Rect::new(LEFT + 188.67 * index as f32, 76., 174., 140.)
}

const fn choice_focus(index: usize) -> usize {
    if index == 0 {
        THEME
    } else {
        index - 1
    }
}

/// With `keyboard` the focus and not the pointer decides what is explained.
pub fn draw(look: Appearance, page: Page, focus: usize, keyboard: bool, still: bool) {
    frame().show(|mouse| {
        paint(look, page, focus, mouse, keyboard, still);
    });
}

fn paint(look: Appearance, page: Page, focus: usize, mouse: Vec2, keyboard: bool, still: bool) {
    dialog_style::panel(OPTIONS);
    plate(
        Rect::new(OPTIONS.x + 1., OPTIONS.y + 1., OPTIONS.w - 2., 34.),
        5.,
        rgb(palette().bar),
    );
    words("Options", 47., 52., 16., rgb(palette().ink));
    words(
        "Changes show at once · OK saves · Esc cancels",
        570.,
        52.,
        16.,
        rgb(palette().muted),
    );
    paint_pages(page, focus, mouse);
    if page == Page::Look {
        paint_previews(look, focus, mouse);
        words(THEME_SAYS, LEFT, 240., 14., rgb(palette().muted));
    }
    let settings = settings(page, &look);
    for (row, setting) in rows(page, &settings).into_iter().zip(&settings) {
        paint_setting(row, setting, focus == setting.id, mouse);
    }
    if page == Page::Access {
        let more = "High contrast (Ctrl+K) and larger cards (Ctrl+Plus) are in the View menu.";
        words(more, LEFT, 200., 14., rgb(palette().muted));
    }
    let pointer = (!keyboard).then_some(mouse);
    paint_shown(look, page, &settings, focus, pointer, still);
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

const THEME_SAYS: &str =
    "A theme sets the table, card faces, card backs and window style in one go.";

/// Show what the choice under the pointer does, or else the one in focus.
fn paint_shown(
    look: Appearance,
    page: Page,
    settings: &[Setting],
    focus: usize,
    mouse: Option<Vec2>,
    still: bool,
) {
    // Beside its choices, a setting shows the one it has.
    let pointed = mouse.and_then(|mouse| {
        if let Some(Target::Control(id)) = target_at(page, &look, mouse) {
            return (id < CHOICES || id == THEME).then_some((id, 0));
        }
        let mut all = rows(page, settings).into_iter().zip(settings);
        let (row, setting) = all.find(|(row, _)| row.contains(mouse))?;
        let choice = choices(row, setting).iter().position(|r| r.contains(mouse));
        Some((setting.id, choice.unwrap_or(setting.selected)))
    });
    let find = |id| settings.iter().find(|setting| setting.id == id);
    let current = |setting: &Setting| (setting.id, setting.selected);
    let (id, choice) = pointed
        .or_else(|| find(focus).map(current))
        .or_else(|| (page != Page::Look).then(|| current(&settings[0])))
        .unwrap_or((THEME, 0));
    let unused = find(id).is_some_and(|setting| setting.unused);
    let shown = match id {
        // Nothing moves, whatever is chosen.
        RIGHT_HOME | DOUBLE_HOME if unused => 2,
        _ if unused => 0,
        _ => choice,
    };
    crate::options_demo::draw(PICTURE, id, shown, look, still);
    let (title, says) = match find(id) {
        Some(setting) => {
            let name = setting.title.trim_end_matches(" · M");
            let title = match id {
                RIGHT_HOME | RIGHT_COLUMN => format!("Right-click, {name}"),
                DOUBLE_HOME | DOUBLE_COLUMN => format!("Double-click, {name}"),
                _ => name.to_owned(),
            };
            let choice = choice.min(setting.choices.len() - 1);
            (
                format!("{title}: {}", setting.choices[choice]),
                if unused { UNUSED } else { setting.says[choice] },
            )
        }
        None => ("Cards and table".to_owned(), THEME_SAYS),
    };
    let left = PICTURE.right() + 20.;
    let room = SHOWN.right() - left;
    let title = crate::art::shortened(&title, 17., room);
    words(&title, left, SHOWN.y + 24., 17., rgb(palette().accent));
    let lines = crate::rules_help::wrap(says, room, |text| crate::art::text_width(text, 16.));
    for (i, line) in lines.iter().enumerate() {
        let y = SHOWN.y + 52. + 23. * i as f32;
        words(line, left, y, 16., rgb(palette().ink));
    }
}

fn paint_pages(page: Page, focus: usize, mouse: Vec2) {
    let side = Rect::new(OPTIONS.x + 1., 62., 168., OPTIONS.bottom() - 63.);
    plate(side, 5., rgb(palette().bar));
    for (i, one) in Page::ALL.into_iter().enumerate() {
        let (r, on) = (page_tab(i), one == page);
        if on && focus == PAGES {
            dialog_style::focus_ring(r);
        }
        scene::button(r, false);
        if on || r.contains(mouse) {
            let fill = if on {
                palette().button
            } else {
                palette().selected
            };
            plate(r, 4., rgb(fill));
        }
        let ink = if on { 0xffffff } else { palette().ink };
        words(one.name(), r.x + 12., r.y + 25., 17., rgb(ink));
    }
}

fn paint_setting(row: Rect, setting: &Setting, focused: bool, mouse: Vec2) {
    if let Some(heading) = setting.heading {
        words(heading, row.x, row.y - 8., 17., rgb(palette().accent));
        dialog_style::rule(row.x, row.y - 1., row.w);
    }
    scene::named(row, focused, || {
        let (choice, says) = (
            setting.choices[setting.selected],
            setting.says[setting.selected],
        );
        format!("{}: {choice}. {says}", setting.title)
    });
    let choices = choices(row, setting);
    let room = choices[0].x - row.x - 14.;
    let lines = [
        (setting.title, 19., 16., palette().ink),
        (setting.about, 37., 13., palette().muted),
    ];
    for (text, down, size, color) in lines {
        words(
            text,
            row.x,
            row.y + down,
            nearly_fitted(text, size, room),
            rgb(color),
        );
    }
    for (i, (r, label)) in choices.into_iter().zip(setting.choices).enumerate() {
        let on = i == setting.selected;
        if focused && on {
            // The whole setting has the focus for a screen reader.
            dialog_style::outline(r);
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
    let face_name = look.visual.face.name();
    for (index, (heading, key, label)) in [
        ("Theme", "T", theme.as_str()),
        ("Table", "F2", look.visual.table.label()),
        ("Card faces", "F3", face_name.as_str()),
        ("Card backs", "F4", look.visual.back.label()),
    ]
    .into_iter()
    .enumerate()
    {
        let r = choice_rect(index);
        scene::row(r, choice_focus(index) == focus);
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
        let picture = Rect::new(r.x + 8., r.y + 21., 70., 98.);
        let face = |r| {
            let card = Card {
                suit: Suit::Hearts,
                rank: Rank::Seven,
            };
            face_themed(r, card, look.visual.face);
        };
        match index {
            0 => {
                look.visual.table.draw(picture);
                let card = Rect::new(picture.x + 7., picture.y + 8., 39., 54.);
                card_back_themed(card, look.visual.back);
                face(card.offset(vec2(17., 28.)));
            }
            1 => look.visual.table.draw(picture),
            2 => face(picture),
            _ => card_back_themed(picture, look.visual.back),
        }
        let text_x = picture.right() + 8.;
        let room = r.right() - text_x - 5.;
        for (text, down, size, color) in [
            (heading, 48., 18., palette().ink),
            (label, 74., 16., palette().muted),
            (&format!("Pick · {key}"), 100., 14., palette().accent),
        ] {
            words(
                text,
                text_x,
                r.y + down,
                nearly_fitted(text, size, room),
                rgb(color),
            );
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
            let mut parts = vec![RESTORE, CANCEL, CLOSE, SHOWN];
            parts.extend((0..Page::ALL.len()).map(page_tab));
            if page == Page::Look {
                parts.extend((0..CHOICES).map(choice_rect));
            }
            let mut targets = Vec::new();
            for (row, setting) in rows(page, &settings).into_iter().zip(&settings) {
                assert!(row.bottom() <= SHOWN.y - 6.);
                assert_eq!(setting.choices.len(), setting.says.len());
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
            parts.extend(
                targets
                    .iter()
                    .map(|(r, _)| *r)
                    .take(targets.len() - 3 - Page::ALL.len()),
            );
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
