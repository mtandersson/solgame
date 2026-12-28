//! Window chrome: a toolbar of icon buttons across the top and a status bar at the bottom.
//! Every button is a fixed slot, so hit testing is the same for every game.
use crate::art::{centered, fitted, rgb, words};
use crate::palette::palette;
use crate::screen_reader::scene;
use macroquad::prelude::*;
use std::cell::RefCell;

use solgame_app::history::RecordedScore;
pub use solgame_app::host::{Command as Tool, HEIGHT};
use solgame_app::host::{Commands, MENUS};
/// Header band height; game boards start below it.
pub const HEADER: f32 = 74.;
const MENU_H: f32 = 24.;
pub const STATUS_TOP: f32 = 665.;
pub const MESSAGE_TOP: f32 = 641.;

pub fn status_top() -> f32 {
    let v = crate::viewport::visible();
    v.bottom()
        - if crate::view_options::current().status {
            crate::H - STATUS_TOP
        } else {
            0.
        }
}

pub fn message_top() -> f32 {
    status_top() - (STATUS_TOP - MESSAGE_TOP)
}

pub fn menu_y(view: crate::view_options::View) -> f32 {
    if view.toolbar {
        0.
    } else {
        HEADER - MENU_H
    }
}

/// The header over a game, whose commands it offers in the menus.
pub fn header() {
    for tool in [
        Tool::Toolbar,
        Tool::Status,
        Tool::Fullscreen,
        Tool::About,
        Tool::Sound,
        Tool::Volume,
        Tool::Speed,
        Tool::Spacing,
        Tool::AutoStart,
        Tool::Autosave,
        Tool::Contrast,
        Tool::ZoomIn,
        Tool::ZoomOut,
        Tool::ZoomReset,
        Tool::ZoomPerGame,
        Tool::Reveal,
        Tool::WinStyle,
        Tool::Exit,
    ] {
        note_shown(tool);
    }
    note_shown(Tool::SelectDeal);
    note_shown(Tool::CopyDeal);
    note_shown(Tool::CopyState);
    note_shown(Tool::Pause);
    note_shown(Tool::Overview);
    note_shown(Tool::Practice);
    note_shown(Tool::Demo);
    note_shown(Tool::Daily);
    note_shown(Tool::Series);
    note_shown(Tool::OwnGame);
    note_shown(Tool::Notes);
    note_shown(Tool::PastDeals);
    note_shown(Tool::Backup);
    let (can_mark, can_return) = BOOKMARK.get();
    if can_mark {
        note_shown(Tool::Mark);
    }
    if can_return {
        note_shown(Tool::ReturnToMark);
    }
    note_shown(Tool::Piles);
    header_bar();
}

/// The header band and the names of the menus.
pub fn header_bar() {
    let v = crate::viewport::visible();
    draw_rectangle(v.x, v.y, v.w, HEADER - v.y, rgb(palette().bar));
    let y = menu_y(crate::view_options::current());
    draw_line(v.x, HEADER, v.x + v.w, HEADER, 1., rgb(palette().border));
    draw_line(
        v.x,
        y + MENU_H,
        v.x + v.w,
        y + MENU_H,
        1.,
        rgb(palette().border),
    );
    let open = MENU.with(|m| m.borrow().open);
    for (i, (name, _)) in MENUS.iter().enumerate() {
        let r = title_rect(i);
        if open == Some(i) {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.24, 0.47, 0.82, 0.22));
        }
        scene::button(r, false);
        words(name, r.x + 10., r.y + 17., 14., rgb(palette().ink));
        draw_line(
            r.x + 10.,
            r.y + 19.,
            r.x + 10. + crate::art::text_width(&name[..1], 14.),
            r.y + 19.,
            1.,
            rgb(palette().ink),
        );
    }
}

#[derive(Default)]
struct MenuState {
    open: Option<usize>,
    focus: Option<usize>,
    last_mouse: Option<Vec2>,
    hover: Option<(Tool, f64)>,
    about: bool,
    pending: Option<Tool>,
    /// Tools the current game shows; the rest are greyed out in the menus.
    auto: bool,
    shown: Vec<Tool>,
    drawn: Vec<Tool>,
}

thread_local! {
    static MENU: RefCell<MenuState> = RefCell::new(MenuState::default());
}

fn title_rect(index: usize) -> Rect {
    let mut x = crate::viewport::visible().x + 6.;
    for (i, (name, _)) in MENUS.iter().enumerate() {
        let w = crate::art::text_width(name, 14.) + 20.;
        if i == index {
            return Rect::new(x, menu_y(crate::view_options::current()), w, MENU_H);
        }
        x += w;
    }
    Rect::new(0., 0., 0., 0.)
}

const ITEM_H: f32 = 26.;
const MENU_W: f32 = 250.;

fn dropdown_rect(index: usize) -> Rect {
    let t = title_rect(index);
    Rect::new(
        t.x,
        t.bottom(),
        MENU_W,
        ITEM_H * MENUS[index].1.len() as f32 + 8.,
    )
}

fn item_rect(menu: usize, item: usize) -> Rect {
    let d = dropdown_rect(menu);
    Rect::new(d.x, d.y + 4. + ITEM_H * item as f32, d.w, ITEM_H)
}

thread_local! {
    static BOOKMARK: std::cell::Cell<(bool, bool)> = const { std::cell::Cell::new((false, false)) };
}

/// Whether the board can be marked now, and whether a mark of this deal exists
/// to return to (#492). Greyed out in the Edit menu otherwise.
pub fn set_bookmark(can_mark: bool, can_return: bool) {
    BOOKMARK.set((can_mark, can_return));
}

/// Note that the toolbar drew `tool` this frame.
pub fn note_shown(tool: Tool) {
    if tool.available() {
        MENU.with(|m| m.borrow_mut().drawn.push(tool));
    }
}

/// Run `tool` as if it had been chosen in the menu bar, on the next frame.
pub fn invoke(tool: Tool) {
    MENU.with(|m| m.borrow_mut().pending = Some(tool));
}

/// Run a command that a screen reader pressed. Like a click, it closes the menu.
#[cfg(all(screen_reader, target_os = "linux"))]
pub fn press(tool: Tool) {
    MENU.with_borrow_mut(|m| m.open = None);
    invoke(tool);
}

/// Whether the menu bar currently offers `tool` (it is listed and enabled).
pub fn available(tool: Tool) -> bool {
    MENU.with(|m| m.borrow().shown.contains(&tool))
}

/// The menu text and shortcut of a command, for other menus that list it.
pub fn menu_text(tool: Tool) -> (&'static str, String) {
    (item_label(tool), tool.key())
}

fn item_label(tool: Tool) -> &'static str {
    match tool {
        Tool::Toolbar if crate::view_options::current().toolbar => "Hide toolbar",
        Tool::Status if crate::view_options::current().status => "Hide status bar",
        Tool::Fullscreen if crate::view_options::current().fullscreen => "Leave fullscreen",
        Tool::Contrast if crate::view_options::current().contrast => "High contrast: On",
        Tool::ZoomReset => match crate::view_options::current().zoom {
            125 => "Reset zoom (125%)",
            150 => "Reset zoom (150%)",
            175 => "Reset zoom (175%)",
            200 => "Reset zoom (200%)",
            _ => "Reset zoom (100%)",
        },
        Tool::ZoomPerGame if crate::view_options::current().zoom_per_game => "Zoom per game: On",
        Tool::Reveal if crate::view_options::current().reveal => "Show hidden cards: On",
        Tool::WinStyle => crate::view_options::current().win.label(),
        Tool::Reveal => "Show hidden cards: Off",
        Tool::Sound => crate::sound::label(false),
        Tool::Autosave => {
            if crate::view_options::current().autosave {
                "Autosave: On"
            } else {
                "Autosave: Off"
            }
        }
        Tool::Volume => crate::sound::label(true),
        Tool::Speed => crate::motion_speed::current().label(),
        Tool::Spacing => solgame_app::card_spacing::current().label(),
        Tool::AutoStart => crate::auto_policy::current().label(),
        Tool::History => "Statistics",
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

/// The Vegas points of every finished deal, shown next to a Vegas score.
/// It comes with whether this deal had help, which cannot earn money.
pub fn set_vegas_total(others: Option<(i64, bool)>) {
    VEGAS_TOTAL.set(others);
}

/// In Vegas the running total over all deals follows the deal's own score.
fn score_text(score: RecordedScore, others: Option<(i64, bool)>) -> String {
    match (score, others) {
        (RecordedScore::Vegas(points), Some((others, helped))) => {
            let counted = if helped { points.min(0) } else { points };
            format!("{} · Total {}", score.label(), others + counted)
        }
        _ => score.label(),
    }
}

pub fn set_auto(on: bool) {
    MENU.with(|m| m.borrow_mut().auto = on);
}
impl MenuState {
    fn select(&mut self, menu: usize) {
        self.open = Some(menu);
        self.focus = MENUS[menu].1.iter().position(|t| self.shown.contains(t));
    }
    fn keyboard(&mut self, key: KeyCode, alt: bool, ctrl: bool) -> bool {
        use KeyCode::*;
        if alt || self.open.is_some() {
            if let Some(menu) = [G, E, V, O, H].iter().position(|&k| k == key) {
                self.select(menu);
                return true;
            }
        }
        if matches!(key, LeftAlt | RightAlt) {
            if self.open.is_none() {
                self.select(0);
            }
            return true;
        }
        if let Some(menu) = self.open {
            let items = MENUS[menu].1;
            match key {
                Escape => self.open = None,
                Left | Right => self
                    .select((menu + if key == Right { 1 } else { MENUS.len() - 1 }) % MENUS.len()),
                Down | Up => {
                    let at = self.focus.unwrap_or(0);
                    self.focus = (1..=items.len())
                        .map(|n| (at + if key == Down { n } else { items.len() - n }) % items.len())
                        .find(|&i| self.shown.contains(&items[i]));
                }
                Enter | KpEnter | Space => {
                    if let Some(tool) = self
                        .focus
                        .map(|i| items[i])
                        .filter(|t| self.shown.contains(t))
                    {
                        self.pending = Some(tool);
                        self.open = None;
                    }
                }
                _ => {}
            }
            return true;
        }
        if ctrl || matches!(key, Key0 | L | T) {
            let commands = Commands {
                enabled: &self.shown,
                toggles: &[],
            };
            if let Some(tool) = commands.resolve(None, Some((key, ctrl))).filter(|t| {
                !matches!(
                    t,
                    Tool::Undo | Tool::Redo | Tool::CopyDeal | Tool::SelectDeal
                )
            }) {
                self.pending = Some(tool);
                return true;
            }
        }
        false
    }
}
pub fn menu_input(mouse: Vec2, pressed: bool, enabled: bool) -> MenuInput {
    let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
    let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    let moved = MENU.with(|m| m.borrow_mut().last_mouse.replace(mouse) != Some(mouse));
    let mut result = menu_input_with(
        pressed && enabled,
        false,
        || {
            (moved || pressed)
                .then(|| (0..MENUS.len()).find(|&i| title_rect(i).contains(mouse)))
                .flatten()
        },
        |menu, item| item_rect(menu, item).contains(mouse),
    );
    MENU.with(|m| {
        let mut m = m.borrow_mut();
        if moved || pressed {
            m.focus = None;
        }
        let pending = m.pending.take();
        if m.about {
            if pressed || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) {
                m.about = false;
            }
            m.open = None;
            result.tool = None;
            result.pauses_auto = true;
        } else if enabled {
            if let Some(t) = result.tool.take() {
                m.pending = Some(t);
            }
            // Dispatch on the next frame, after Enter and mouse presses have cleared.
            if !pressed && pending.is_none() {
                for k in get_keys_pressed() {
                    if m.keyboard(k, alt, ctrl) {
                        result.pauses_auto = true;
                        if m.pending.is_some() {
                            break;
                        }
                    }
                }
            }
            if pending == Some(Tool::About) {
                m.about = true;
                result.pauses_auto = true;
            } else {
                result.tool = pending;
            }
        } else {
            m.open = None;
        }
        let hovered = if enabled && !result.pauses_auto && crate::view_options::current().toolbar {
            m.shown
                .iter()
                .copied()
                .find(|t| t.index() <= Tool::Draw.index() && t.rect().contains(mouse))
        } else {
            None
        };
        if m.hover.map(|(t, _)| t) != hovered {
            m.hover = hovered.map(|t| (t, crate::ui_time::seconds()));
        }
        result
    })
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
                let choice = if pressed && title != Some(current) {
                    MENUS[current]
                        .1
                        .iter()
                        .enumerate()
                        .find(|&(i, _)| item_hit(current, i))
                        .map(|(_, &tool)| tool)
                } else {
                    None
                };
                let commands = Commands {
                    enabled: &m.shown,
                    toggles: &[],
                };
                (pressed, commands.resolve(choice, None))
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

/// The menu or box that lies over everything else, for a screen reader.
#[cfg(screen_reader)]
pub fn open_title() -> Option<&'static str> {
    MENU.with_borrow(|m| match (m.about, m.open) {
        (true, _) => Some("About Solgame"),
        (_, open) => open.map(|i| MENUS[i].0),
    })
}

/// Draw the open drop-down above everything else.
pub fn draw_menu(mouse: Vec2) {
    MENU.with(|m| {
        let m = m.borrow();
        if m.about {
            let r = Rect::new(222., 190., 556., 258.);
            scene::cover();
            crate::art::plate(r, 10., rgb(palette().surface));
            for (i, text) in [
                concat!("Solgame ", env!("CARGO_PKG_VERSION")),
                "Free software: GNU General Public License, version 3 only",
                "Illustrated cards: Adrian Kennard (CC0), CardMeister (Unlicense)",
                if cfg!(target_arch = "wasm32") {
                    "Source and licences: add licenses/ to the page address"
                } else {
                    "See LICENSE or share/doc/solgame in the Nix package"
                },
                if cfg!(target_arch = "wasm32") {
                    "They cover Solgame, card art, fonts and libraries."
                } else {
                    "Card art: crates/solgame-app/assets/cards/README.md"
                },
                if cfg!(target_arch = "wasm32") {
                    ""
                } else {
                    "Fonts: crates/solgame-app/assets/fonts/LICENSE-DejaVu.txt"
                },
                "Enter, Esc or click to close",
            ]
            .iter()
            .enumerate()
            {
                centered(
                    text,
                    500.,
                    r.y + 40. + 30. * i as f32,
                    if i == 0 { 24. } else { 15. },
                    rgb(palette().ink),
                );
            }
            return;
        }
        let Some(open) = m.open else {
            if let Some((tool, _)) = m
                .hover
                .filter(|(_, t)| crate::ui_time::seconds() - t >= 0.5)
            {
                let label = format!("{} ({})", item_label(tool), tool.key());
                let w = crate::art::text_width(&label, 15.) + 20.;
                let x = (tool.rect().center().x - w / 2.).clamp(0., crate::W - w);
                let r = Rect::new(x, tool.rect().bottom() + 5., w, 28.);
                crate::art::plate(r, 4., rgb(palette().surface));
                centered(&label, r.center().x, r.y + 19., 15., rgb(palette().ink));
            }
            return;
        };
        let d = dropdown_rect(open);
        scene::cover();
        draw_rectangle(d.x + 2., d.y + 2., d.w, d.h, Color::new(0., 0., 0., 0.25));
        draw_rectangle(d.x, d.y, d.w, d.h, rgb(palette().surface));
        draw_rectangle_lines(d.x, d.y, d.w, d.h, 1., rgb(palette().border));
        let view = crate::view_options::current();
        let commands = Commands {
            enabled: &m.shown,
            toggles: &[
                (Tool::Toolbar, view.toolbar),
                (Tool::Status, view.status),
                (Tool::Fullscreen, view.fullscreen),
                (Tool::Contrast, view.contrast),
                (Tool::ZoomPerGame, view.zoom_per_game),
                (Tool::Reveal, view.reveal),
                (Tool::Autosave, view.autosave),
                (Tool::Auto, m.auto),
                (Tool::Sound, crate::sound::enabled()),
                (Tool::PileHelp, crate::pile_help::enabled()),
            ],
        };
        for (i, &tool) in MENUS[open].1.iter().enumerate() {
            let r = item_rect(open, i);
            let state = commands.state(tool);
            let enabled = state.enabled;
            let hot = enabled && m.focus.map_or_else(|| r.contains(mouse), |at| at == i);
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
            scene::command(Some(tool), "", r, hot, enabled);
            if state.checked == Some(true) {
                draw_circle(r.x + 6., r.center().y, 2.5, ink);
            }
            words(item_label(tool), r.x + 12., r.y + 18., 14., ink);
            let key = tool.key();
            if !key.is_empty() {
                let key_x = r.x + r.w - 12. - crate::art::text_width(&key, 12.);
                words(&key, key_x, r.y + 18., 12., ink);
            }
        }
    });
}

/// One toolbar button. `label` replaces the default caption (for toggles and
/// confirmations); `hot` marks a pressed or pending state.
pub fn button(tool: Tool, label: Option<&str>, hot: bool, mouse: Vec2) {
    if !crate::view_options::current().toolbar {
        return;
    }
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
    let label = label.unwrap_or(tool.label());
    scene::command(Some(tool), label, r, false, true);
    glyph(tool, r.center().x, r.y + 13., rgb(palette().accent));
    centered(label, r.x + r.w / 2., r.y + 35., 14., rgb(palette().ink));
}

pub fn disabled(tool: Tool) {
    if !crate::view_options::current().toolbar {
        return;
    }
    let r = tool.rect();
    let ink = rgb(palette().muted);
    scene::command(Some(tool), tool.label(), r, false, false);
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
        Tool::Hint => {
            draw_circle_lines(cx, cy - 3., 6., 2., c);
            line(-3., 5., 3., 5.);
            line(-2., 8., 2., 8.);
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
        | Tool::CopyState
        | Tool::Toolbar
        | Tool::Status
        | Tool::Fullscreen
        | Tool::Sound
        | Tool::Volume
        | Tool::Autosave
        | Tool::Contrast
        | Tool::ZoomIn
        | Tool::ZoomOut
        | Tool::ZoomReset
        | Tool::ZoomPerGame
        | Tool::Reveal
        | Tool::WinStyle
        | Tool::About
        | Tool::Pause
        | Tool::Speed
        | Tool::Spacing
        | Tool::AutoStart
        | Tool::Notes
        | Tool::PastDeals
        | Tool::Backup
        | Tool::Mark
        | Tool::ReturnToMark
        | Tool::Piles
        | Tool::Overview
        | Tool::Practice
        | Tool::Demo
        | Tool::Daily
        | Tool::Series
        | Tool::OwnGame
        | Tool::Exit => {} // Menu only; no toolbar hit target.
        Tool::Help => {
            draw_circle_lines(cx, cy, 9., 2., c);
            centered("?", cx, cy + 5., 15., c);
        }
    }
}

pub const STUCK: &str = "No more useful moves.";
/// Whether the message stands beside the ways out of a deal that is over.
fn offers_exits(text: &str) -> bool {
    [STUCK, crate::lost_warning::TEXT].contains(&text)
}
const EXITS: [(Tool, &str); 3] = [
    (Tool::Undo, "Undo (U)"),
    (Tool::Replay, "Replay deal (R)"),
    (Tool::New, "New deal (N)"),
];
fn exit_rect(i: usize) -> Rect {
    Rect::new(518. + i as f32 * 154., message_top() + 1., 148., 22.)
}
pub fn stuck_tool(mouse: Vec2) -> Option<Tool> {
    EXITS
        .iter()
        .enumerate()
        .find(|(i, _)| exit_rect(*i).contains(mouse))
        .map(|(_, entry)| entry.0)
}
/// The start of a long title, up to a whole word.
fn brief(title: &str) -> std::borrow::Cow<'_, str> {
    const MOST: usize = 34;
    let Some((cut, _)) = title.char_indices().nth(MOST) else {
        return title.into();
    };
    let start = &title[..cut];
    let words = start.rfind(' ').map_or(start, |space| &start[..space]);
    format!("{}…", words.trim_end_matches([',', ':'])).into()
}

/// Live game feedback shares a slim band, separate from the deal identity.
pub fn message(text: &str) {
    message_with_supply(text, None);
}

pub fn message_with_supply(text: &str, supply: Option<&str>) {
    let v = crate::viewport::visible();
    draw_rectangle(
        v.x,
        message_top(),
        v.w,
        STATUS_TOP - MESSAGE_TOP,
        rgb(palette().surface),
    );
    if offers_exits(text) {
        for (i, &(tool, label)) in EXITS.iter().enumerate() {
            let r = exit_rect(i);
            scene::command(Some(tool), label, r, false, true);
            draw_rectangle(r.x, r.y, r.w, r.h, rgb(palette().bar));
            centered(label, r.center().x, r.y + 16., 15., rgb(palette().ink));
        }
    }
    let y = message_top() + 17.;
    if let Some(supply) = supply {
        // Keep the exhausted-game action buttons and use the feedback area
        // even when the optional deal/status footer is turned off.
        let end = if offers_exits(text) {
            exit_rect(0).x
        } else {
            v.right()
        };
        let room = end - v.x - 28.;
        let supply_w = crate::art::text_width(supply, 14.).min(room * 0.6);
        let x = end - supply_w - 14.;
        words(
            supply,
            x,
            y,
            fitted(supply, 14., supply_w),
            rgb(palette().ink),
        );
        words(
            text,
            v.x + 14.,
            y,
            fitted(text, 17., x - v.x - 26.),
            rgb(palette().accent),
        );
    } else {
        words(text, v.x + 14., y, 17., rgb(palette().accent));
    }
}

pub fn clock(ms: u64) -> String {
    let seconds = ms / 1000;
    let minutes = seconds / 60;
    if minutes < 60 {
        format!("{minutes:02}:{:02}", seconds % 60)
    } else {
        format!("{}:{:02}:{:02}", minutes / 60, minutes % 60, seconds % 60)
    }
}

thread_local! {
    /// Where `status` last drew the game and deal; empty while the bar is hidden.
    static VEGAS_TOTAL: std::cell::Cell<Option<(i64, bool)>> = const { std::cell::Cell::new(None) };
    static IDENTITY: std::cell::Cell<Option<Rect>> = const { std::cell::Cell::new(None) };
}

/// Whether `mouse` is on the game and deal at the bottom left, which copies the
/// game state when clicked (#798).
pub fn identity_hit(mouse: Vec2) -> bool {
    IDENTITY.get().is_some_and(|rect| rect.contains(mouse))
}

/// The empty bar at the bottom.
pub fn status_bar() {
    if !crate::view_options::current().status {
        return;
    }
    let v = crate::viewport::visible();
    let top = status_top();
    draw_rectangle(v.x, top, v.w, v.bottom() - top, rgb(palette().bar));
    draw_line(v.x, top, v.x + v.w, top, 1., rgb(palette().border));
}

/// Fixed proportions in virtual coordinates, with each label fitted to its cell.
pub fn status(
    title: &str,
    progress: solgame_app::history::Win,
    remaining: Option<(&str, usize)>,
    show_timer: bool,
) {
    IDENTITY.set(None);
    if !crate::view_options::current().status {
        return;
    }
    let score = progress
        .score
        .map(|score| score_text(score, VEGAS_TOTAL.get()));
    let vegas = matches!(progress.score, Some(RecordedScore::Vegas(_)));
    let v = crate::viewport::visible();
    let top = status_top();
    status_bar();
    // The names of own rules can be long; the deal number must stay readable.
    let title = brief(title);
    let cells = [
        (
            match (score.is_some(), vegas) {
                (true, true) => 0.26,
                (true, false) => 0.32,
                _ => 0.44,
            },
            crate::series::caption(progress.deal).map_or_else(
                || format!("{title} · Deal #{}", progress.deal.seed),
                |place| format!("{title} · {place} · Deal #{}", progress.deal.seed),
            ),
        ),
        (0.16, format!("Moves {}", progress.moves)),
        (
            0.16,
            if show_timer {
                format!("Time {}", clock(progress.elapsed_ms))
            } else {
                String::new()
            },
        ),
        (
            0.14,
            remaining.map_or_else(String::new, |(label, count)| format!("{label} {count}")),
        ),
        (
            match (score.is_some(), vegas) {
                (true, true) => 0.18,
                (true, false) => 0.12,
                _ => 0.,
            },
            score.unwrap_or_default(),
        ),
        (0.10, String::from("F1 Help")),
    ];
    let identity = Rect::new(v.x, top, 14. + (v.w - 28.) * cells[0].0, v.bottom() - top);
    IDENTITY.set(Some(identity));
    if identity.contains(crate::pointer()) {
        draw_rectangle(
            identity.x,
            identity.y,
            identity.w,
            identity.h,
            rgb(palette().selected),
        );
    }
    let mut x = v.x + 14.;
    for (fraction, label) in cells {
        let width = (v.w - 28.) * fraction;
        if !label.is_empty() {
            let size = fitted(&label, 14., width - 8.);
            words(&label, x, top + 14., size, rgb(palette().ink));
        }
        x += width;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_title_ends_at_a_word() {
        assert_eq!(brief("Klondike · Draw 1"), "Klondike · Draw 1");
        assert_eq!(
            brief("Klondike: 3 decks, 3 free cells, draw 2, move whole runs"),
            "Klondike: 3 decks, 3 free cells…"
        );
    }

    #[test]
    fn only_a_vegas_score_shows_the_running_total() {
        let vegas = RecordedScore::Vegas(-42);
        assert_eq!(
            score_text(vegas, Some((-52, true))),
            "Vegas -42 · Total -94"
        );
        assert_eq!(score_text(vegas, None), "Vegas -42");
        let ahead = RecordedScore::Vegas(8);
        assert_eq!(score_text(ahead, Some((-52, false))), "Vegas 8 · Total -44");
        assert_eq!(score_text(ahead, Some((-52, true))), "Vegas 8 · Total -52");
        let standard = RecordedScore::Standard(15);
        assert_eq!(score_text(standard, Some((-52, false))), "Standard 15");
    }

    #[test]
    fn timer_changes_format_after_an_hour() {
        assert_eq!(clock(0), "00:00");
        assert_eq!(clock(3599999), "59:59");
        assert_eq!(clock(3600000), "1:00:00");
        assert_eq!(clock(360061000), "100:01:01");
    }
    const ALL: [Tool; 15] = [
        Tool::Games,
        Tool::Change,
        Tool::New,
        Tool::Replay,
        Tool::Undo,
        Tool::Redo,
        Tool::Hint,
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
            assert!(rect.y + rect.h <= status_top());
            assert!(rect.x + rect.w <= crate::W);
        }
    }
    #[test]
    fn edit_menu_pauses_real_klondike_scheduler_through_open_idle_and_close() {
        use crate::{command, Action};
        use solgame_app::generic_table::GenericTable;
        use solgame_core::engine::Game as _;
        let edit = MENUS.iter().position(|(name, _)| *name == "Edit").unwrap();
        let auto = MENUS[edit]
            .1
            .iter()
            .position(|&tool| tool == Tool::Auto)
            .unwrap();
        let mut table = GenericTable::new("klondike-draw1", 5).unwrap();
        let mut confirmation = None;
        table.toggle_autoplay();

        let opened = menu_input_with(true, false, || Some(edit), |_, _| false);
        assert!(opened.consumed && opened.pauses_auto);
        table.advance_autoplay(1.0, opened.pauses_auto);
        let idle = menu_input_with(false, false, || None, |_, _| false);
        assert!(!idle.consumed && idle.pauses_auto);
        table.advance_autoplay(10.0, idle.pauses_auto);
        assert_eq!(table.game.move_count(), 0);

        let closed = menu_input_with(true, false, || None, |_, _| false);
        assert!(closed.consumed && closed.pauses_auto);
        table.advance_autoplay(11.0, closed.pauses_auto);
        table.advance_autoplay(11.21, false);
        assert_eq!(table.game.move_count(), 0);
        table.advance_autoplay(11.23, false);
        assert_eq!(table.game.move_count(), 1);
        table.advance_autoplay(11.23, false);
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
        table.advance_autoplay(12.0, chosen.pauses_auto);
        table.advance_autoplay(30.0, false);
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
            &[
                Games, Save, Resume, Help, Look, New, Replay, Undo, Redo, Hint,
            ],
            &[
                Games, Save, Resume, Help, Look, New, Replay, Undo, Redo, Hint, History,
            ],
            &[
                Games, Save, Resume, Help, Look, New, Replay, Undo, Redo, Hint, History, Change,
            ],
            &[
                Games, Save, Resume, Help, Look, New, Replay, Undo, Redo, Hint, History, Change,
                Auto,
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
    fn menu_labels_leave_room_for_their_shortcut() {
        // A rough proxy, not a measurement: the dropdown is 250 wide at 14 px, which
        // holds about 26 average characters beside a shortcut. Check wide labels by eye.
        for &tool in MENUS.iter().flat_map(|(_, tools)| *tools) {
            let label = item_label(tool);
            assert!(
                label.chars().count() <= 26,
                "{label:?} is too long for the menu"
            );
        }
        for policy in [
            crate::auto_policy::Policy::Keep,
            crate::auto_policy::Policy::PerGame,
            crate::auto_policy::Policy::StartOff,
        ] {
            assert!(policy.label().chars().count() <= 26, "{}", policy.label());
        }
    }

    #[test]
    fn menu_shortcuts_are_unique_and_skip_unavailable_actions() {
        let mut state = MenuState::default();
        for &tool in MENUS.iter().flat_map(|(_, tools)| *tools) {
            assert!(!state
                .shown
                .iter()
                .any(|other| other.code() == tool.code() && other.command().2 == tool.command().2));
            state.shown.push(tool);
        }
        state.shown.retain(|t| *t != Tool::Redo);
        use KeyCode::*;
        assert!(state.keyboard(LeftAlt, true, false));
        assert_eq!(state.open, Some(0));
        assert!(state.keyboard(E, true, false));
        assert!(state.keyboard(Down, false, false));
        assert!(state.keyboard(Enter, false, false));
        assert_eq!(state.pending.take(), Some(Tool::Hint));
        assert_eq!(state.open, None);
        assert!(state.keyboard(G, true, false));
        assert!(state.keyboard(Left, false, false));
        assert_eq!(state.open, Some(4));
        assert!(state.keyboard(Escape, false, false));
        assert_eq!(state.open, None);
        assert!(state.keyboard(T, false, true));
        assert_eq!(state.pending.take(), Some(Tool::Toolbar));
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
}
