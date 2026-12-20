//! Window chrome: a toolbar of icon buttons across the top and a status bar at the bottom.
//! Every button is a fixed slot, so hit testing is the same for every game.
use crate::art::{centered, rgb, words};
use crate::palette::palette;
use macroquad::prelude::*;
use std::cell::RefCell;

const X0: f32 = 14.;
const PITCH: f32 = 70.;
const Y: f32 = 28.;
pub const HEIGHT: f32 = 42.;
const WIDTH: f32 = 68.;
/// Header band height; game boards start below it.
pub const HEADER: f32 = 74.;
const MENU_H: f32 = 24.;
pub const STATUS_TOP: f32 = 665.;
pub const MESSAGE_TOP: f32 = 641.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    // Slot order is the declaration order. Buttons every game shows come first,
    // then those only some games offer, so a game never has a gap in its toolbar.
    Games,
    Save,
    Resume,
    Help,
    Look,
    New,
    Replay,
    Undo,
    Redo,
    History,
    Change,
    Auto,
    Finish,
    Draw,
    PileHelp,
    SelectDeal,
    CopyDeal,
    Exit,
    About,
    Fullscreen,
}

impl Tool {
    const fn index(self) -> usize {
        self as usize
    }

    pub const fn rect(self) -> Rect {
        Rect::new(X0 + PITCH * self.index() as f32, Y, WIDTH, HEIGHT)
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Games => "Games",
            Self::Change => "Change",
            Self::New => "New",
            Self::Replay => "Replay",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Finish => "Finish",
            Self::Auto => "Auto",
            Self::Draw => "Draw",
            Self::History => "Stats",
            Self::Look => "Look",
            Self::Save => "Save",
            Self::Resume => "Continue",
            Self::Help => "Help",
            Self::PileHelp => "Pile help",
            Self::SelectDeal => "Select deal…",
            Self::CopyDeal => "Copy deal",
            Self::Exit => "Exit",
            Self::About => "About",
            Self::Fullscreen => "Full screen",
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::Games => "F10",
            Self::Change => "F9",
            Self::New => "N",
            Self::Replay => "R",
            Self::Undo => "U, Ctrl+Z",
            Self::Redo => "Ctrl+Y",
            Self::Finish => "F8",
            Self::Auto => "F7",
            Self::Draw => "F6",
            Self::History => "F5",
            Self::Look => "A",
            Self::Save => "F11",
            Self::Resume => "F12",
            Self::Help => "F1",
            Self::PileHelp => "",
            Self::SelectDeal => "Ctrl+G",
            Self::CopyDeal => "Ctrl+C",
            Self::Exit => "Ctrl+Q",
            Self::About => "",
            Self::Fullscreen => "Alt+Enter",
        }
    }

    /// Commands that live only in the menus: they have no toolbar button.
    const fn menu_only(self) -> bool {
        matches!(
            self,
            Self::PileHelp
                | Self::SelectDeal
                | Self::CopyDeal
                | Self::Exit
                | Self::About
                | Self::Fullscreen
        )
    }
}

/// Paint the header band behind the toolbar.
pub fn header() {
    for tool in [
        Tool::SelectDeal,
        Tool::CopyDeal,
        Tool::Exit,
        Tool::About,
        Tool::Fullscreen,
    ] {
        note_shown(tool);
    }
    let v = crate::viewport::visible();
    draw_rectangle(v.x, v.y, v.w, HEADER - v.y, rgb(palette().bar));
    draw_line(v.x, HEADER, v.x + v.w, HEADER, 1., rgb(palette().border));
    draw_line(v.x, MENU_H, v.x + v.w, MENU_H, 1., rgb(palette().border));
    let open = MENU.with(|m| m.borrow().open);
    for (i, (name, _)) in MENUS.iter().enumerate() {
        let r = title_rect(i);
        if open == Some(i) {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.24, 0.47, 0.82, 0.22));
        }
        words(name, r.x + 10., r.y + 17., 14., rgb(palette().ink));
        if MENU.with(|m| m.borrow().show_mnemonics) {
            // The mnemonic is the title's first letter: Alt+G, Alt+E and so on.
            let w = crate::art::text_width(&name[..1], 14.);
            draw_line(
                r.x + 10.,
                r.y + 20.,
                r.x + 10. + w,
                r.y + 20.,
                1.,
                rgb(palette().ink),
            );
        }
    }
}

/// Drop-down menus. Every item is an existing toolbar action, so choosing one
/// behaves exactly like clicking that toolbar button.
const MENUS: [(&str, &[Tool]); 5] = [
    (
        "Game",
        &[
            Tool::New,
            Tool::Replay,
            Tool::SelectDeal,
            Tool::CopyDeal,
            Tool::Games,
            Tool::Change,
            Tool::Save,
            Tool::Resume,
            Tool::Exit,
        ],
    ),
    (
        "Edit",
        &[Tool::Undo, Tool::Redo, Tool::Finish, Tool::Auto, Tool::Draw],
    ),
    ("View", &[Tool::History, Tool::Fullscreen]),
    ("Options", &[Tool::Look]),
    ("Help", &[Tool::Help, Tool::PileHelp, Tool::About]),
];

#[derive(Default)]
struct MenuState {
    open: Option<usize>,
    /// Tools the current game shows; the rest are greyed out in the menus.
    shown: Vec<Tool>,
    drawn: Vec<Tool>,
    /// Item highlighted by the keyboard in the open menu.
    item: usize,
    /// The About dialog is showing.
    about: bool,
    /// Alt went down and nothing else was pressed since: releasing it opens the menu bar.
    alt_clean: bool,
    /// Menu titles show their underlined mnemonics.
    show_mnemonics: bool,
    /// Keyboard input belongs to the menus this frame, not the board.
    blocked: bool,
    /// A dialog or panel is up: no menu keys, no tooltips.
    modal: bool,
    /// The open menu last frame, to reset the highlight when it changes.
    last_open: Option<usize>,
    hover: Option<(Tool, f64)>,
}

thread_local! {
    static MENU: RefCell<MenuState> = RefCell::new(MenuState::default());
}

fn title_rect(index: usize) -> Rect {
    let mut x = crate::viewport::visible().x + 6.;
    for (i, (name, _)) in MENUS.iter().enumerate() {
        let w = crate::art::text_width(name, 14.) + 20.;
        if i == index {
            return Rect::new(x, 0., w, MENU_H);
        }
        x += w;
    }
    Rect::new(0., 0., 0., 0.)
}

const ITEM_H: f32 = 26.;
const MENU_W: f32 = 210.;

fn dropdown_rect(index: usize) -> Rect {
    let t = title_rect(index);
    Rect::new(
        t.x,
        MENU_H,
        MENU_W,
        ITEM_H * MENUS[index].1.len() as f32 + 8.,
    )
}

fn item_rect(menu: usize, item: usize) -> Rect {
    let d = dropdown_rect(menu);
    Rect::new(d.x, d.y + 4. + ITEM_H * item as f32, d.w, ITEM_H)
}

/// Note that the toolbar drew `tool` this frame.
pub fn note_shown(tool: Tool) {
    MENU.with(|m| m.borrow_mut().drawn.push(tool));
}

fn item_label(tool: Tool) -> &'static str {
    match tool {
        Tool::About => "About Solgame…",
        Tool::Exit => "Exit",
        Tool::Fullscreen => "Full screen",
        Tool::Games => "Choose game…",
        Tool::Change => "Change game",
        Tool::Resume => "Continue saved game",
        Tool::Look => "Appearance…",
        Tool::Help => "Rules for this game",
        Tool::PileHelp => crate::pile_help::menu_label(),
        Tool::Auto => "Auto-play",
        Tool::Draw => "Draw 1 / Draw 3",
        other => other.label(),
    }
}

/// Handle a primary-button press and the Escape key. Returns whether the menu
/// took the click and, when an item was chosen, the tool it stands for.
pub struct MenuInput {
    pub consumed: bool,
    pub tool: Option<Tool>,
    pub pauses_auto: bool,
}

/// Whether the menus own the keyboard this frame (a menu or About is open, or
/// a key was just used by one), so the board must not also act on it.
pub fn keys_blocked() -> bool {
    MENU.with(|m| m.borrow().blocked)
}

/// Keys the menus read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Nav {
    Left,
    Right,
    Up,
    Down,
    Enter,
    Escape,
}

fn first_enabled(menu: usize, shown: &[Tool]) -> usize {
    MENUS[menu]
        .1
        .iter()
        .position(|t| shown.contains(t))
        .unwrap_or(0)
}

/// Move the keyboard highlight to the next enabled item in `dir` (wrapping).
fn step_item(menu: usize, from: usize, dir: isize, shown: &[Tool]) -> usize {
    let items = MENUS[menu].1;
    let n = items.len() as isize;
    (1..=n)
        .map(|k| (from as isize + dir * k).rem_euclid(n) as usize)
        .find(|&i| shown.contains(&items[i]))
        .unwrap_or(from)
}

fn open_menu(m: &mut MenuState, index: usize) {
    m.open = Some(index);
    m.item = first_enabled(index, &m.shown);
}

/// Apply one navigation key to an open menu; returns the tool chosen by Enter.
fn navigate(m: &mut MenuState, nav: Nav) -> Option<Tool> {
    let open = m.open?;
    match nav {
        Nav::Escape => m.open = None,
        Nav::Left | Nav::Right => {
            let n = MENUS.len();
            let next = if nav == Nav::Left { n - 1 } else { 1 };
            open_menu(m, (open + next) % n);
        }
        Nav::Up => m.item = step_item(open, m.item, -1, &m.shown),
        Nav::Down => m.item = step_item(open, m.item, 1, &m.shown),
        Nav::Enter => {
            let tool = MENUS[open].1.get(m.item).copied()?;
            if m.shown.contains(&tool) {
                m.open = None;
                return Some(tool);
            }
        }
    }
    None
}

/// The menu a mnemonic letter opens (Alt+G, Alt+E, Alt+V, Alt+O, Alt+H).
fn mnemonic(key: KeyCode) -> Option<usize> {
    let letter = match key {
        KeyCode::G => 'G',
        KeyCode::E => 'E',
        KeyCode::V => 'V',
        KeyCode::O => 'O',
        KeyCode::H => 'H',
        _ => return None,
    };
    MENUS.iter().position(|(name, _)| name.starts_with(letter))
}

pub fn menu_input(mouse: Vec2, pressed: bool, modal: bool) -> MenuInput {
    // Keyboard first: Alt opens the bar, arrows walk it, Enter chooses.
    let pressed_keys = get_keys_pressed();
    let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
    let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    let alt_released = is_key_released(KeyCode::LeftAlt) || is_key_released(KeyCode::RightAlt);
    let alt_pressed =
        pressed_keys.contains(&KeyCode::LeftAlt) || pressed_keys.contains(&KeyCode::RightAlt);
    let mut key_tool = None;
    let mut handled = false;
    MENU.with(|m| {
        let mut m = m.borrow_mut();
        m.modal = modal;
        m.show_mnemonics = !modal && (alt || m.open.is_some());
        if pressed {
            m.alt_clean = false;
        }
        let other = pressed_keys
            .iter()
            .any(|k| !matches!(k, KeyCode::LeftAlt | KeyCode::RightAlt));
        if modal {
            // A dialog owns the keyboard: the menus stay out of its way.
            m.open = None;
            m.alt_clean = false;
        } else if alt_pressed {
            m.alt_clean = true;
        } else if other {
            m.alt_clean = false;
        }
        if modal {
        } else if m.about {
            let close = pressed
                || [KeyCode::Escape, KeyCode::Enter, KeyCode::Space]
                    .iter()
                    .any(|k| pressed_keys.contains(k));
            if close {
                m.about = false;
            }
            handled = close || !pressed_keys.is_empty();
        } else if alt && !ctrl && pressed_keys.contains(&KeyCode::Enter) {
            key_tool = Some(Tool::Fullscreen);
            handled = true;
        } else if ctrl && !alt && pressed_keys.contains(&KeyCode::Q) {
            key_tool = Some(Tool::Exit);
            handled = true;
        } else if let Some(index) = (alt && !ctrl)
            .then(|| pressed_keys.iter().find_map(|&k| mnemonic(k)))
            .flatten()
        {
            if m.open == Some(index) {
                m.open = None;
            } else {
                open_menu(&mut m, index);
            }
            handled = true;
        } else if alt_released && m.alt_clean {
            m.alt_clean = false;
            if m.open.is_some() {
                m.open = None;
            } else {
                open_menu(&mut m, 0);
            }
            handled = true;
        } else if m.open.is_some() {
            for (key, nav) in [
                (KeyCode::Left, Nav::Left),
                (KeyCode::Right, Nav::Right),
                (KeyCode::Up, Nav::Up),
                (KeyCode::Down, Nav::Down),
                (KeyCode::Enter, Nav::Enter),
                (KeyCode::Space, Nav::Enter),
                (KeyCode::Escape, Nav::Escape),
            ] {
                if pressed_keys.contains(&key) {
                    handled = true;
                    key_tool = key_tool.or(navigate(&mut m, nav));
                }
            }
        }
    });
    let mut input = menu_input_with(
        pressed,
        false,
        || (0..MENUS.len()).find(|&i| title_rect(i).contains(mouse)),
        |menu, item| item_rect(menu, item).contains(mouse),
    );
    // A pointer-chosen item and a key-chosen one are handled the same way.
    let mut tool = key_tool.or(input.tool);
    MENU.with(|m| {
        let mut m = m.borrow_mut();
        if pressed && input.consumed && !m.about {
            m.item = m.open.map_or(0, |open| first_enabled(open, &m.shown));
        }
        match tool {
            Some(Tool::About) => {
                m.about = true;
                tool = None;
            }
            Some(Tool::Exit) => {
                macroquad::miniquad::window::order_quit();
                tool = None;
            }
            _ => {}
        }
        if m.open != m.last_open {
            m.item = m.open.map_or(0, |open| first_enabled(open, &m.shown));
            m.last_open = m.open;
        }
        let about_click = pressed && m.about;
        input.consumed |= about_click || handled;
        input.pauses_auto |= m.open.is_some() || m.about || handled;
        m.blocked = m.open.is_some() || m.about || handled;
    });
    input.tool = tool;
    input
}

fn menu_input_with(
    pressed: bool,
    escape: bool,
    title_hit: impl FnOnce() -> Option<usize>,
    item_hit: impl Fn(usize, usize) -> bool,
) -> MenuInput {
    MENU.with(|m| {
        let mut m = m.borrow_mut();
        m.shown = std::mem::take(&mut m.drawn);
        let was_open = m.open.is_some();
        let (consumed, tool) = if escape && was_open {
            m.open = None;
            (false, None)
        } else {
            let title = title_hit();
            if let Some(open) = m.open {
                let current = title.unwrap_or(open);
                m.open = (!pressed).then_some(current);
                let tool = if pressed && title != Some(current) {
                    MENUS[current]
                        .1
                        .iter()
                        .enumerate()
                        .find(|&(i, _)| item_hit(current, i))
                        .map(|(_, &tool)| tool)
                        .filter(|tool| m.shown.contains(tool))
                } else {
                    None
                };
                (pressed, tool)
            } else if let (true, Some(i)) = (pressed, title) {
                m.open = Some(i);
                (true, None)
            } else {
                (false, None)
            }
        };
        MenuInput {
            consumed,
            tool,
            pauses_auto: was_open || m.open.is_some() || consumed,
        }
    })
}

/// Draw the open drop-down above everything else.
pub fn draw_menu(mouse: Vec2) {
    draw_tooltip(mouse, get_time());
    draw_about();
    MENU.with(|m| {
        let m = m.borrow();
        let Some(open) = m.open else { return };
        let d = dropdown_rect(open);
        draw_rectangle(d.x + 2., d.y + 2., d.w, d.h, Color::new(0., 0., 0., 0.25));
        draw_rectangle(d.x, d.y, d.w, d.h, rgb(palette().surface));
        draw_rectangle_lines(d.x, d.y, d.w, d.h, 1., rgb(palette().border));
        for (i, &tool) in MENUS[open].1.iter().enumerate() {
            let r = item_rect(open, i);
            let enabled = m.shown.contains(&tool);
            let hot = enabled && (r.contains(mouse) || m.item == i);
            if hot {
                draw_rectangle(r.x + 2., r.y, r.w - 4., r.h, rgb(palette().button));
            }
            let ink = if hot {
                rgb(0xffffff)
            } else if enabled {
                rgb(palette().ink)
            } else {
                rgb(palette().muted)
            };
            words(item_label(tool), r.x + 12., r.y + 18., 14., ink);
            let key = tool.key();
            if !key.is_empty() {
                let key_x = r.x + r.w - 12. - crate::art::text_width(key, 12.);
                words(key, key_x, r.y + 18., 12., ink);
            }
        }
    });
}

/// One toolbar button. `label` replaces the default caption (for toggles and
/// confirmations); `hot` marks a pressed or pending state.
pub fn button(tool: Tool, label: Option<&str>, hot: bool, mouse: Vec2) {
    let r = tool.rect();
    let hover = r.contains(mouse);
    if hot || hover {
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            if hot {
                Color::new(0.24, 0.47, 0.82, 0.24)
            } else {
                Color::new(0.24, 0.47, 0.82, 0.14)
            },
        );
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1., Color::new(0.24, 0.47, 0.82, 0.55));
    }
    glyph(tool, r.center().x, r.y + 13., rgb(palette().accent));
    centered(
        label.unwrap_or(tool.label()),
        r.x + r.w / 2.,
        r.y + 35.,
        14.,
        rgb(palette().ink),
    );
}

pub fn disabled(tool: Tool) {
    let r = tool.rect();
    let ink = rgb(palette().muted);
    glyph(tool, r.center().x, r.y + 13., ink);
    centered(tool.label(), r.center().x, r.y + 35., 14., ink);
}
fn glyph(tool: Tool, cx: f32, cy: f32, c: Color) {
    let line =
        |ax: f32, ay: f32, bx: f32, by: f32| draw_line(cx + ax, cy + ay, cx + bx, cy + by, 2., c);
    match tool {
        Tool::New => {
            line(-6., 0., 6., 0.);
            line(0., -6., 0., 6.);
        }
        Tool::Replay => {
            draw_circle_lines(cx, cy, 7., 2., c);
            draw_triangle(
                vec2(cx - 11., cy - 6.),
                vec2(cx - 3., cy - 6.),
                vec2(cx - 7., cy + 1.),
                c,
            );
        }
        Tool::Redo => {
            line(-8., 0., 8., 0.);
            line(8., 0., 2., -6.);
            line(8., 0., 2., 6.);
        }
        Tool::Undo => {
            line(-8., 0., 8., 0.);
            line(-8., 0., -2., -6.);
            line(-8., 0., -2., 6.);
        }
        Tool::Finish | Tool::Auto => {
            draw_triangle(
                vec2(cx - 8., cy - 7.),
                vec2(cx - 8., cy + 7.),
                vec2(cx, cy),
                c,
            );
            draw_triangle(vec2(cx, cy - 7.), vec2(cx, cy + 7.), vec2(cx + 8., cy), c);
        }
        Tool::Draw => {
            draw_rectangle_lines(cx - 7., cy - 9., 11., 15., 2., c);
            draw_rectangle_lines(cx - 3., cy - 5., 11., 15., 2., c);
        }
        Tool::Games | Tool::Change => {
            for (dx, dy) in [(-8., -8.), (1., -8.), (-8., 1.), (1., 1.)] {
                draw_rectangle_lines(cx + dx, cy + dy, 7., 7., 2., c);
            }
        }
        Tool::History => {
            line(-8., 8., 8., 8.);
            for (x, h) in [(-6., 8.), (-1., 16.), (4., 11.)] {
                draw_rectangle(cx + x, cy + 8. - h, 4., h, c);
            }
        }
        Tool::Look => {
            line(-8., -4., 8., -4.);
            line(-8., 4., 8., 4.);
            draw_circle(cx - 3., cy - 4., 3., c);
            draw_circle(cx + 3., cy + 4., 3., c);
        }
        Tool::Save => {
            draw_rectangle_lines(cx - 8., cy - 8., 16., 16., 2., c);
            draw_rectangle(cx - 4., cy - 8., 8., 5., c);
        }
        Tool::Resume => {
            draw_rectangle_lines(cx - 8., cy - 8., 16., 16., 2., c);
            draw_triangle(
                vec2(cx - 3., cy - 5.),
                vec2(cx - 3., cy + 5.),
                vec2(cx + 5., cy),
                c,
            );
        }
        Tool::PileHelp
        | Tool::SelectDeal
        | Tool::CopyDeal
        | Tool::Exit
        | Tool::About
        | Tool::Fullscreen => {} // Menu only; no toolbar hit target.
        Tool::Help => {
            draw_circle_lines(cx, cy, 9., 2., c);
            centered("?", cx, cy + 5., 15., c);
        }
    }
}

pub const STUCK: &str = "No more useful moves.";
const EXITS: [(Tool, &str); 3] = [
    (Tool::Undo, "Undo (U)"),
    (Tool::Replay, "Replay deal (R)"),
    (Tool::New, "New deal (N)"),
];
fn exit_rect(i: usize) -> Rect {
    Rect::new(518. + i as f32 * 154., MESSAGE_TOP + 1., 148., 22.)
}
pub fn stuck_tool(mouse: Vec2) -> Option<Tool> {
    EXITS
        .iter()
        .enumerate()
        .find(|(i, _)| exit_rect(*i).contains(mouse))
        .map(|(_, entry)| entry.0)
}
/// Live game feedback shares a slim band, separate from the deal identity.
pub fn message(text: &str) {
    let v = crate::viewport::visible();
    draw_rectangle(
        v.x,
        MESSAGE_TOP,
        v.w,
        STATUS_TOP - MESSAGE_TOP,
        rgb(palette().surface),
    );
    if text == STUCK {
        for (i, (_, label)) in EXITS.iter().enumerate() {
            let r = exit_rect(i);
            draw_rectangle(r.x, r.y, r.w, r.h, rgb(palette().bar));
            centered(label, r.center().x, r.y + 16., 15., rgb(palette().ink));
        }
    }
    words(
        text,
        v.x + 14.,
        MESSAGE_TOP + 17.,
        17.,
        rgb(palette().accent),
    );
}

fn clock(ms: u64) -> String {
    let seconds = ms / 1000;
    let minutes = seconds / 60;
    if minutes < 60 {
        format!("{minutes:02}:{:02}", seconds % 60)
    } else {
        format!("{}:{:02}:{:02}", minutes / 60, minutes % 60, seconds % 60)
    }
}

/// Fixed proportions in virtual coordinates, with each label fitted to its cell.
pub fn status(
    title: &str,
    progress: solgame_app::history::Win,
    remaining: (&str, usize),
    show_timer: bool,
) {
    let v = crate::viewport::visible();
    draw_rectangle(
        v.x,
        STATUS_TOP,
        v.w,
        v.y + v.h - STATUS_TOP,
        rgb(palette().bar),
    );
    draw_line(
        v.x,
        STATUS_TOP,
        v.x + v.w,
        STATUS_TOP,
        1.,
        rgb(palette().border),
    );
    let cells = [
        (0.44, format!("{title} · Deal #{}", progress.deal.seed)),
        (0.16, format!("Moves {}", progress.moves)),
        (
            0.16,
            if show_timer {
                format!("Time {}", clock(progress.elapsed_ms))
            } else {
                String::new()
            },
        ),
        (0.14, format!("{} {}", remaining.0, remaining.1)),
        (0.10, String::from("F1 Help")),
    ];
    let mut x = v.x + 14.;
    for (fraction, label) in cells {
        let width = (v.w - 28.) * fraction;
        if !label.is_empty() {
            let size = 14. * ((width - 8.) / crate::art::text_width(&label, 14.).max(1.)).min(1.);
            words(
                &label,
                x,
                STATUS_TOP + 14.,
                size.floor(),
                rgb(palette().ink),
            );
        }
        x += width;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timer_changes_format_after_an_hour() {
        assert_eq!(clock(0), "00:00");
        assert_eq!(clock(3599999), "59:59");
        assert_eq!(clock(3600000), "1:00:00");
        assert_eq!(clock(360061000), "100:01:01");
    }
    const ALL: [Tool; 14] = [
        Tool::Games,
        Tool::Change,
        Tool::New,
        Tool::Replay,
        Tool::Undo,
        Tool::Redo,
        Tool::Finish,
        Tool::Auto,
        Tool::Draw,
        Tool::History,
        Tool::Look,
        Tool::Save,
        Tool::Resume,
        Tool::Help,
    ];

    #[test]
    fn stuck_buttons_route_to_the_toolbar_without_covering_the_status() {
        for (i, (tool, _)) in EXITS.iter().enumerate() {
            let rect = exit_rect(i);
            assert_eq!(stuck_tool(rect.center()), Some(*tool));
            assert!(rect.y + rect.h <= STATUS_TOP);
            assert!(rect.x + rect.w <= crate::W);
        }
    }
    #[test]
    fn edit_menu_pauses_real_klondike_scheduler_through_open_idle_and_close() {
        use crate::{command, play_keys, tick_klondike_automation, Action, Table};
        let edit = MENUS.iter().position(|(name, _)| *name == "Edit").unwrap();
        let auto = MENUS[edit]
            .1
            .iter()
            .position(|&tool| tool == Tool::Auto)
            .unwrap();
        let mut table = Table::new(5);
        let mut due = 0.0;
        let mut confirmation = None;
        assert!(play_keys(&mut table, |key| key == KeyCode::F7, false));

        let opened = menu_input_with(true, false, || Some(edit), |_, _| false);
        assert!(opened.consumed && opened.pauses_auto);
        tick_klondike_automation(&mut table, &mut due, 1.0, opened.pauses_auto);
        let idle = menu_input_with(false, false, || None, |_, _| false);
        assert!(!idle.consumed && idle.pauses_auto);
        tick_klondike_automation(&mut table, &mut due, 10.0, idle.pauses_auto);
        assert_eq!(table.game.move_count(), 0);

        let closed = menu_input_with(true, false, || None, |_, _| false);
        assert!(closed.consumed && closed.pauses_auto);
        tick_klondike_automation(&mut table, &mut due, 11.0, closed.pauses_auto);
        tick_klondike_automation(&mut table, &mut due, 11.21, false);
        assert_eq!(table.game.move_count(), 0);
        tick_klondike_automation(&mut table, &mut due, 11.23, false);
        assert_eq!(table.game.move_count(), 1);
        tick_klondike_automation(&mut table, &mut due, 11.23, false);
        assert_eq!(table.game.move_count(), 1);

        menu_input_with(true, false, || Some(edit), |_, _| false);
        note_shown(Tool::Auto);
        let chosen = menu_input_with(true, false, || None, |m, i| (m, i) == (edit, auto));
        assert!(chosen.consumed && chosen.pauses_auto && chosen.tool == Some(Tool::Auto));
        let (action, _, _, _) = crate::BTNS
            .iter()
            .find(|(action, _, x, w)| {
                *action == Action::Auto
                    && crate::button_rect(*x, *w).contains(Tool::Auto.rect().center())
            })
            .unwrap();
        command(&mut table, *action, &mut confirmation);
        tick_klondike_automation(&mut table, &mut due, 12.0, chosen.pauses_auto);
        tick_klondike_automation(&mut table, &mut due, 30.0, false);
        assert_eq!(table.game.move_count(), 1);
        assert!(!table.autoplay_enabled());

        menu_input_with(true, false, || Some(edit), |_, _| false);
        let escaped = menu_input_with(false, true, || None, |_, _| false);
        assert!(!escaped.consumed && escaped.pauses_auto);
        assert!(!menu_input_with(false, false, || None, |_, _| false).pauses_auto);
    }

    #[test]
    fn each_game_toolbar_is_contiguous() {
        use Tool::*;
        let sets: [&[Tool]; 5] = [
            &[Games, Save, Resume, Help, Look, New, Replay, Undo, Redo],
            &[
                Games, Save, Resume, Help, Look, New, Replay, Undo, Redo, History,
            ],
            &[
                Games, Save, Resume, Help, Look, New, Replay, Undo, Redo, History, Change,
            ],
            &[
                Games, Save, Resume, Help, Look, New, Replay, Undo, Redo, History, Change, Auto,
            ],
            &ALL,
        ];
        for set in sets {
            let mut slots: Vec<usize> = set.iter().map(|t| t.index()).collect();
            slots.sort_unstable();
            assert_eq!(slots, (0..set.len()).collect::<Vec<_>>());
        }
    }

    #[test]
    fn dropdowns_keep_every_compact_toolbar_action_and_shortcut() {
        for tool in ALL {
            assert_eq!(
                MENUS
                    .iter()
                    .flat_map(|(_, tools)| *tools)
                    .filter(|&&t| t == tool)
                    .count(),
                1
            );
            assert!(!tool.key().is_empty());
        }
    }

    #[test]
    fn slots_fit_the_header_and_never_overlap() {
        for (i, a) in ALL.iter().enumerate() {
            let r = a.rect();
            assert!(r.x >= 0. && r.x + r.w <= 1000.);
            assert!(r.y >= MENU_H && r.bottom() < HEADER);
            for b in &ALL[i + 1..] {
                assert!(!r.overlaps(&b.rect()));
            }
        }
    }

    fn open_state(menu: usize) -> MenuState {
        let mut m = MenuState {
            shown: MENUS
                .iter()
                .flat_map(|(_, tools)| tools.iter().copied())
                .collect(),
            ..Default::default()
        };
        open_menu(&mut m, menu);
        m
    }

    #[test]
    fn arrows_walk_the_menus_and_items_and_enter_chooses() {
        let mut m = open_state(0);
        assert_eq!(m.item, 0);
        assert_eq!(navigate(&mut m, Nav::Down), None);
        assert_eq!(m.item, 1);
        assert_eq!(navigate(&mut m, Nav::Up), None);
        navigate(&mut m, Nav::Up);
        assert_eq!(m.item, MENUS[0].1.len() - 1, "wraps to the last item");
        navigate(&mut m, Nav::Right);
        assert_eq!(m.open, Some(1));
        navigate(&mut m, Nav::Left);
        navigate(&mut m, Nav::Left);
        assert_eq!(m.open, Some(MENUS.len() - 1), "wraps to the last menu");
        let mut game = open_state(0);
        assert_eq!(navigate(&mut game, Nav::Enter), Some(MENUS[0].1[0]));
        assert_eq!(game.open, None);
        navigate(&mut m, Nav::Escape);
        assert_eq!(m.open, None);
    }

    #[test]
    fn disabled_items_are_skipped_and_cannot_be_chosen() {
        let mut m = open_state(1);
        m.shown.retain(|t| *t != MENUS[1].1[1]);
        navigate(&mut m, Nav::Down);
        assert_eq!(m.item, 2, "skips the disabled second item");
        m.item = 1;
        assert_eq!(navigate(&mut m, Nav::Enter), None);
        assert_eq!(m.open, Some(1), "a disabled item keeps the menu open");
    }

    #[test]
    fn mnemonics_match_the_menu_titles() {
        for (key, name) in [
            (KeyCode::G, "Game"),
            (KeyCode::E, "Edit"),
            (KeyCode::V, "View"),
            (KeyCode::O, "Options"),
            (KeyCode::H, "Help"),
        ] {
            assert_eq!(MENUS[mnemonic(key).unwrap()].0, name);
        }
        assert_eq!(mnemonic(KeyCode::Q), None);
    }

    #[test]
    fn every_menu_item_shows_a_shortcut_unless_it_has_none_by_design() {
        for (_, tools) in MENUS {
            for tool in tools {
                assert!(
                    !tool.key().is_empty() || matches!(tool, Tool::PileHelp | Tool::About),
                    "{tool:?}"
                );
                assert!(!tooltip_text(*tool).is_empty());
            }
        }
        assert_eq!(tooltip_text(Tool::Redo), "Redo (Ctrl+Y)");
    }
}

const TIP_DELAY: f64 = 0.5;

/// After a short hover, name a toolbar button and its shortcut just below it,
/// so the tip never covers the button it describes.
fn draw_tooltip(mouse: Vec2, now: f64) {
    MENU.with(|m| {
        let mut m = m.borrow_mut();
        let over = m
            .shown
            .iter()
            .copied()
            .find(|t| !t.menu_only() && t.rect().contains(mouse))
            .filter(|_| m.open.is_none() && !m.about && !m.modal);
        m.hover = match (over, m.hover) {
            (Some(tool), Some((held, since))) if tool == held => Some((tool, since)),
            (Some(tool), _) => Some((tool, now)),
            (None, _) => None,
        };
        let Some((tool, since)) = m.hover else { return };
        if now - since < TIP_DELAY {
            return;
        }
        let text = tooltip_text(tool);
        let r = tool.rect();
        let w = crate::art::text_width(&text, 13.) + 16.;
        let view = crate::viewport::visible();
        let x = r.x.min(view.right() - w - 4.).max(view.x + 4.);
        let y = r.bottom() + 5.;
        draw_rectangle(x, y, w, 22., rgb(palette().surface));
        draw_rectangle_lines(x, y, w, 22., 1., rgb(palette().border));
        words(&text, x + 8., y + 16., 13., rgb(palette().ink));
    });
}

fn tooltip_text(tool: Tool) -> String {
    let key = tool.key();
    if key.is_empty() {
        item_label(tool).to_owned()
    } else {
        format!("{} ({key})", item_label(tool))
    }
}

const ABOUT: [&str; 6] = [
    "Solitaire for Linux and other platforms.",
    "Card faces: Adrian Kennard (CC0), adapted by CardMeister",
    "(Unlicense). Optional decks are CC0 or public domain.",
    "Interface font: DejaVu Sans (free licence).",
    "Licences and provenance sit beside the assets in",
    "crates/solgame-app/assets, and in the repository.",
];

fn draw_about() {
    if !MENU.with(|m| m.borrow().about) {
        return;
    }
    let view = crate::viewport::visible();
    draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0., 0., 0., 0.35));
    let (w, h) = (470., 66. + 22. * ABOUT.len() as f32 + 34.);
    let (x, y) = (view.x + (view.w - w) / 2., view.y + (view.h - h) / 2.);
    draw_rectangle(x, y, w, h, rgb(palette().surface));
    draw_rectangle_lines(x, y, w, h, 1., rgb(palette().border));
    words(
        &format!("Solgame {}", env!("CARGO_PKG_VERSION")),
        x + 20.,
        y + 38.,
        24.,
        rgb(palette().ink),
    );
    for (i, line) in ABOUT.iter().enumerate() {
        words(
            line,
            x + 20.,
            y + 70. + 22. * i as f32,
            14.,
            rgb(palette().ink),
        );
    }
    words(
        "Click or press Esc to close.",
        x + 20.,
        y + h - 14.,
        13.,
        rgb(palette().muted),
    );
}
