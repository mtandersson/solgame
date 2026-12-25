//! The game library draws its own layout diagrams from the rules registry.
//! They show the piles where the table deals them, not particular cards.
use super::layout::Layout as PickerLayout;
use super::own_rules::Editor;
use super::{Catalog, PlayStatus, SpecGame, STATUS_CHIPS};
use crate::art::{plate, rgb, shortened, strong, text_width, turned, words};
use crate::dialog_style;
use crate::help_map::Map;
use crate::palette::palette;
use crate::screen_reader::scene;
use macroquad::prelude::*;
use solgame_app::card_spacing;
use solgame_core::engine::{registry::Family, ZoneRole};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

impl PickerLayout {
    pub(super) fn control(self, rect: Rect) -> Rect {
        let compact = self.compact;
        let size = if compact {
            if rect == FILTER {
                Rect::new(25., 57., 430., 48.)
            } else if rect == DECKS {
                Rect::new(466., 9., 235., 44.)
            } else if rect == DIFFICULTY {
                Rect::new(712., 9., 261., 44.)
            } else if rect == SORT {
                Rect::new(466., 57., 235., 48.)
            } else if rect == SURPRISE {
                Rect::new(712., 57., 261., 48.)
            } else if rect == GALLERY {
                Rect::new(25., 216., 948., 196.)
            } else if rect == PREV {
                Rect::new(700., 421., 131., 47.)
            } else if rect == SHOW_ALL {
                Rect::new(480., 421., 211., 47.)
            } else if rect == NEXT {
                Rect::new(842., 421., 131., 47.)
            } else if rect == STAR {
                Rect::new(485., 619., 136., 50.)
            } else if rect == RULES_BUTTON {
                Rect::new(630., 619., 128., 50.)
            } else if rect == OWN_RULES {
                Rect::new(322., 619., 154., 50.)
            } else if rect == START {
                Rect::new(767., 619., 206., 50.)
            } else if rect == BACK {
                Rect::new(25., 619., 172., 50.)
            } else {
                rect
            }
        } else {
            rect
        };
        if rect == GALLERY {
            Rect {
                w: size.w + self.extra.x,
                h: size.h + self.extra.y,
                ..size.offset(self.upper_left())
            }
        } else if rect == START
            || rect == PREV
            || rect == NEXT
            || rect == SHOW_ALL
            || (compact && (rect == STAR || rect == RULES_BUTTON || rect == OWN_RULES))
        {
            size.offset(self.lower_right())
        } else if rect == BACK {
            size.offset(self.lower_left())
        } else if rect == STAR || rect == RULES_BUTTON || rect == OWN_RULES {
            size.offset(self.upper_right())
        } else {
            size.offset(self.upper_left())
        }
    }

    pub(super) fn columns(self) -> usize {
        let gallery = self.control(GALLERY);
        if self.compact {
            2
        } else {
            (((gallery.w + 5.) / 194.) as usize).clamp(3, 5)
        }
    }

    pub(super) fn capacity(self) -> usize {
        let gallery = self.control(GALLERY);
        let rows = ((gallery.h + 6.) / self.row_pitch()) as usize;
        let columns = self.columns();
        columns * rows.clamp(1, SpecGame::all().len().div_ceil(columns))
    }

    /// Tiles to draw: the full rows, and the next one when enough of it fits
    /// to show that there is more below.
    pub(super) fn tiles(self) -> usize {
        const WORTH_SHOWING: f32 = 30.;
        let next_row = self.row(self.capacity());
        if self.control(GALLERY).bottom() - next_row.y >= WORTH_SHOWING {
            self.capacity() + self.columns()
        } else {
            self.capacity()
        }
    }

    fn row_pitch(self) -> f32 {
        if self.compact {
            100.
        } else {
            114. + (self.extra.y / 8.).min(35.)
        }
    }

    pub(super) fn row(self, index: usize) -> Rect {
        let gallery = self.control(GALLERY);
        let cols = self.columns();
        let pitch = (gallery.w + 5.) / cols as f32;
        Rect::new(
            gallery.x + (index % cols) as f32 * pitch,
            gallery.y + (index / cols) as f32 * self.row_pitch(),
            pitch - 6.,
            self.row_pitch() - 6.,
        )
    }

    /// Play status chips: one row above the games, wide enough for each name.
    pub(super) fn chip(self, i: usize) -> Rect {
        const SHARES: [f32; STATUS_CHIPS] = [0.145, 0.18, 0.155, 0.185, 0.128, 0.207];
        let row = if self.compact {
            Rect::new(25., 180., 954. + self.extra.x, 30.)
        } else {
            Rect::new(209., 141., 745. + self.extra.x, 26.)
        };
        let before: f32 = SHARES[..i].iter().sum();
        Rect::new(row.x + before * row.w, row.y, SHARES[i] * row.w - 6., row.h)
            .offset(self.upper_left())
    }
}
pub(super) const PREV: Rect = Rect::new(575., 525., 70., 24.);
pub(super) const SHOW_ALL: Rect = Rect::new(397., 525., 170., 24.);
pub(super) const NEXT: Rect = Rect::new(652., 525., 74., 24.);
pub(super) const FILTER: Rect = Rect::new(209., 102., 325., 33.);
pub(super) const DECKS: Rect = Rect::new(542., 62., 186., 33.);
pub(super) const DIFFICULTY: Rect = Rect::new(748., 62., 200., 33.);
pub(super) const SORT: Rect = Rect::new(542., 102., 186., 33.);
pub(super) const SURPRISE: Rect = Rect::new(748., 102., 200., 33.);
pub(super) const GALLERY: Rect = Rect::new(209., 181., 520., 338.);
pub(super) const BACK: Rect = Rect::new(50., 584., 132., 36.);
pub(super) const RULES_BUTTON: Rect = Rect::new(748., 467., 200., 33.);
pub(super) const OWN_RULES: Rect = Rect::new(748., 506., 200., 33.);
pub(super) const STAR: Rect = Rect::new(748., 428., 200., 33.);
pub(super) const START: Rect = Rect::new(726., 576., 222., 46.);
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Focus {
    Search,
    Rail,
    Decks,
    Difficulty,
    Status,
    Gallery,
}
impl Focus {
    /// The order Tab goes through.
    pub(super) const ORDER: [Self; 6] = [
        Self::Search,
        Self::Rail,
        Self::Decks,
        Self::Difficulty,
        Self::Status,
        Self::Gallery,
    ];

    pub(super) fn next(self, back: bool) -> Self {
        let count = Self::ORDER.len();
        let at = Self::ORDER.iter().position(|&f| f == self).unwrap_or(0);
        Self::ORDER[(at + if back { count - 1 } else { 1 }) % count]
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Sort {
    #[default]
    Catalog,
    Name,
    Family,
    Recent,
    Played,
}
impl Sort {
    pub(super) const ALL: [Self; 5] = [
        Self::Catalog,
        Self::Name,
        Self::Family,
        Self::Recent,
        Self::Played,
    ];

    pub(super) fn next(self) -> Self {
        match self {
            Self::Catalog => Self::Name,
            Self::Name => Self::Family,
            Self::Family => Self::Recent,
            Self::Recent => Self::Played,
            Self::Played => Self::Catalog,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Catalog => "Catalog order",
            Self::Name => "Name",
            Self::Family => "Family",
            Self::Recent => "Recent",
            Self::Played => "Most played",
        }
    }
}
pub(crate) const fn family_name(f: Family) -> &'static str {
    match f {
        Family::BakersDozen => "Baker’s Dozen",
        Family::Calculation => "Calculation",
        Family::Canfield => "Canfield",
        Family::Castles => "Castles",
        Family::CellsAndStock => "Cells & stock",
        Family::Fans => "Fans",
        Family::FortyThieves => "Forty Thieves",
        Family::FreeCell => "FreeCell",
        Family::Golf => "Golf",
        Family::Klondike => "Klondike",
        Family::Row => "Accordion",
        Family::Gaps => "Gaps & Montana",
        Family::Hands => "Poker & cribbage",
        Family::Memory => "Memory",
        Family::Pairs => "Pairs",
        Family::Reserves => "Reserves",
        Family::ShortPiles => "Short piles",
        Family::Spider => "Spider",
        Family::Pyramid => "Pyramid",
        Family::Yukon => "Yukon",
        Family::Other => "Other",
    }
}
pub(super) fn families() -> Vec<Family> {
    let mut list = Vec::new();
    for &v in SpecGame::all().iter() {
        let f = v.metadata().family;
        if !list.contains(&f) {
            list.push(f)
        }
    }
    list.sort_by_key(|f| (*f == Family::Other, family_name(*f)));
    list
}
/// Names and searches compare without case, accents and apostrophes.
pub(super) fn plain(text: &str) -> String {
    text.to_lowercase()
        .replace(['’', '\''], "")
        .replace('é', "e")
}

/// How a game is found by the words of a `plain` query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Found {
    ByTitle,
    ByOtherName(&'static str),
}

fn find(title: &str, others: &'static [&'static str], query: &str) -> Option<Found> {
    let title = plain(title);
    let all_in = |name: &str| query.split_whitespace().all(|word| name.contains(word));
    if all_in(&title) {
        return Some(Found::ByTitle);
    }
    let other = others
        .iter()
        .find(|other| all_in(&format!("{title} {}", plain(other))));
    other.map(|other| Found::ByOtherName(other))
}

pub(super) fn match_indices(
    entries: impl Iterator<Item = (usize, SpecGame, bool)>,
    query: &str,
) -> Vec<usize> {
    entries
        .filter(|&(_, game, enabled)| {
            enabled && find(game.title(), game.metadata().other_names, query).is_some()
        })
        .map(|(id, ..)| id)
        .collect()
}

/// How well a game fits a `plain` query, best first: by its whole title, by
/// words of its title, or only by another name.
pub(super) fn closeness(game: SpecGame, query: &str) -> u8 {
    if plain(game.title()) == query.trim() {
        0
    } else if find(game.title(), &[], query).is_some() {
        1
    } else {
        2
    }
}

/// The games that fit what the player typed, best first.
#[cfg(all(feature = "tui", not(target_arch = "wasm32")))]
pub(crate) fn search(games: &[SpecGame], typed: &str) -> Vec<SpecGame> {
    let query = plain(typed);
    let all = games.iter().enumerate().map(|(i, &game)| (i, game, true));
    let mut found: Vec<SpecGame> = match_indices(all, &query)
        .into_iter()
        .map(|i| games[i])
        .collect();
    if !query.trim().is_empty() {
        found.sort_by_key(|&game| closeness(game, &query));
    }
    found
}

/// A game's title, with the other name that the search found it by.
fn found_title(game: SpecGame, query: &str) -> String {
    match find(game.title(), game.metadata().other_names, &plain(query)) {
        Some(Found::ByOtherName(other)) => format!("{} ({other})", game.title()),
        _ => game.title().into(),
    }
}
fn label(t: &str, x: f32, y: f32, size: f32, max: f32, ink: u32) {
    words(&shortened(t, size, max), x, y, size, rgb(ink));
}
/// A game in the list. Its title can be cut short on the screen.
fn note_game(c: &Catalog, id: usize, r: Rect) {
    let v = c.games[id];
    scene::named(r, id == c.selected && c.focus == Focus::Gallery, || {
        let saved = if c.saved[id] { ", saved deal" } else { "" };
        let favorite = if c.favorites[id] { ", favorite" } else { "" };
        let family = family_name(v.metadata().family);
        format!("{}, {family}{saved}{favorite}", v.title())
    });
}
fn button_surface(r: Rect, active: bool, focused: bool) {
    scene::button(r, focused);
    plate(
        r,
        5.,
        rgb(if active {
            palette().button
        } else {
            palette().bar
        }),
    );
    if focused {
        // On a filled button the accent colour does not show, so use a white line inside.
        let (inset, ink) = if active {
            (3., 0xffffff)
        } else {
            (0., palette().accent)
        };
        draw_rectangle_lines(
            r.x + inset,
            r.y + inset,
            r.w - 2. * inset,
            r.h - 2. * inset,
            2.,
            rgb(ink),
        );
    }
}

/// Letter size of the library's buttons and search field.
pub(super) fn text_size(layout: PickerLayout) -> f32 {
    if layout.compact {
        18.
    } else {
        15.
    }
}

fn button(layout: PickerLayout, r: Rect, t: &str, active: bool, focused: bool) {
    button_surface(r, active, focused);
    let size = text_size(layout);
    label(
        t,
        r.x + 10.,
        r.center().y + size / 3.,
        size,
        r.w - 20.,
        if active { 0xffffff } else { palette().ink },
    );
}

fn count_positions(r: Rect, digits: f32) -> (f32, f32) {
    let count_x = r.right() - 10. - digits;
    (count_x, (count_x - (r.x + 10.) - 8.).max(0.))
}

fn category_button(c: &Catalog, i: usize, r: Rect) {
    let (name, count) = c.category(i);
    let focused = c.focus == Focus::Rail && c.rail_index == i;
    counted_button(c.layout, r, name, &count.to_string(), c.active(i), focused);
}

fn filter_buttons(c: &Catalog) {
    for (i, r) in c.rail_entries() {
        category_button(c, i, r);
    }
    if let Some(pager) = c.rail_pager() {
        let arrows = if c.layout.compact {
            ["◀", "▶"]
        } else {
            ["▲", "▼"]
        };
        for ((r, arrow), more) in pager.into_iter().zip(arrows).zip(c.rail_more()) {
            button_surface(r, false, false);
            let size = text_size(c.layout);
            let ink = if more {
                palette().ink
            } else {
                palette().border
            };
            let x = r.center().x - text_width(arrow, size) / 2.;
            words(arrow, x, r.center().y + size / 3., size, rgb(ink));
        }
    }
    for (rect, text, set, focus) in [
        (DECKS, c.decks_label(), c.decks.is_some(), Focus::Decks),
        (
            DIFFICULTY,
            c.difficulty_label(),
            c.difficulty.is_some(),
            Focus::Difficulty,
        ),
    ] {
        let rect = c.layout.control(rect);
        button(c.layout, rect, &text, set, c.focus == focus);
    }
    for i in 0..STATUS_CHIPS {
        status_button(c, i);
    }
}

fn status_button(c: &Catalog, i: usize) {
    let (name, count) = match i.checked_sub(1).map(|i| PlayStatus::ALL[i]) {
        None => ("Any status", String::new()),
        Some(status) => (
            status.label(),
            c.status_count(status)
                .map_or_else(|| "–".into(), |n| n.to_string()),
        ),
    };
    let active = c.status_position() == i;
    counted_button(
        c.layout,
        c.layout.chip(i),
        name,
        &count,
        active,
        c.focus == Focus::Status && active,
    );
}

fn counted_button(
    layout: PickerLayout,
    r: Rect,
    name: &str,
    count: &str,
    active: bool,
    focused: bool,
) {
    button_surface(r, active, focused);
    let size = if layout.compact { 18. } else { 15. };
    let ink = if active { 0xffffff } else { palette().ink };
    let (count_x, name_w) = if count.is_empty() {
        (r.right(), r.w - 20.)
    } else {
        count_positions(r, text_width(count, size))
    };
    let y = r.center().y + size / 3.;
    label(name, r.x + 10., y, size, name_w, ink);
    words(count, count_x, y, size, rgb(ink));
}

/// Thumbnail cards never get larger than this share of the table's cards.
const MAX_THUMBNAIL_SCALE: f32 = 0.3;

/// Scale and offset that centre a map in a thumbnail.
fn thumbnail_fit(map: &Map, rect: Rect) -> impl Fn(Rect) -> Rect {
    let bounds = map.bounds();
    let scale = ((rect.w - 8.) / bounds.w)
        .min((rect.h - 8.) / bounds.h)
        .min(MAX_THUMBNAIL_SCALE);
    move |card| {
        let at = rect.center() + (card.point() - bounds.center()) * scale;
        Rect::new(at.x, at.y, card.w * scale, card.h * scale)
    }
}

type MapKey = (&'static str, u32);

thread_local! {
    /// Opening maps by game and card spacing; dealing one is too slow for every frame.
    static MAPS: RefCell<HashMap<MapKey, Option<Rc<Map>>>> = RefCell::default();
}

fn opening_map(v: SpecGame) -> Option<Rc<Map>> {
    let key = (v.spec().id.as_str(), card_spacing::factor().to_bits());
    MAPS.with_borrow_mut(|maps| {
        maps.entry(key)
            .or_insert_with(|| Map::opening(v).map(Rc::new))
            .clone()
    })
}

fn diagram(v: SpecGame, r: Rect) {
    plate(r, 4., rgb(0x275947));
    let Some(map) = opening_map(v) else {
        return;
    };
    let fit = thumbnail_fit(&map, r);
    for pile in map.piles() {
        let ink = match pile.role {
            _ if pile.empty => 0x77a38a,
            ZoneRole::Stock => 0xba6c51,
            ZoneRole::Cell | ZoneRole::Foundation | ZoneRole::Discard => 0x77a38a,
            _ => 0xf4ead5,
        };
        for &card in &pile.cards {
            let z = fit(card);
            turned(z, pile.angle, || {
                draw_rectangle(z.x, z.y, z.w, z.h, rgb(ink));
                // Half of the line falls outside, so this is one pixel at least.
                draw_rectangle_lines(z.x, z.y, z.w, z.h, 2., rgb(0x365745));
            });
        }
    }
}
fn detail(c: &Catalog) {
    let l = c.layout;
    let origin = l.upper_right();
    let x = 748. + origin.x;
    let label = |t: &str, x, y, size, w, ink| label(t, x, y + origin.y, size, w, ink);
    let words = |t: &str, x, y, size, ink| words(t, x, y + origin.y, size, ink);
    let button = |r, t: &str, active, focused| button(l, l.control(r), t, active, focused);
    let w = 200.;
    if c.matches.is_empty() {
        words("No selection", x, 203., 17., rgb(palette().muted));
        return;
    }
    let v = c.games[c.selected];
    let m = v.metadata();
    label(v.title(), x, 197., 19., w, palette().ink);
    diagram(v, Rect::new(x, 210. + origin.y, w, 84.));
    let decks = v.spec().decks;
    label(
        &format!(
            "{} · {} deck{}",
            family_name(m.family),
            decks,
            if decks == 1 { "" } else { "s" }
        ),
        x,
        317.,
        15.,
        w,
        palette().ink,
    );
    label(
        &format!("Difficulty: {:?}", m.difficulty),
        x,
        339.,
        15.,
        w,
        palette().ink,
    );
    let stats = c
        .stats
        .as_ref()
        .and_then(|s| s.as_ref().ok())
        .map(|s| s.for_variant(v));
    label(
        &stats.map_or_else(
            || "Record unavailable".into(),
            |s| format!("{} played · {} won", s.played(), s.wins),
        ),
        x,
        361.,
        15.,
        w,
        palette().muted,
    );
    let paragraph = |text: &str, mut y: f32, lines: usize| {
        let mut line = String::new();
        let mut left = lines;
        for word in text.split_whitespace() {
            let next = if line.is_empty() {
                word.into()
            } else {
                format!("{line} {word}")
            };
            if left > 1 && text_width(&next, 14.) > w && !line.is_empty() {
                words(&line, x, y, 14., rgb(palette().muted));
                line = word.into();
                y += 16.;
                left -= 1;
            } else {
                line = next;
            }
        }
        label(&line, x, y, 14., w, palette().muted);
    };
    paragraph(v.metadata().rules.summary, 385., 3);
    if !m.other_names.is_empty() {
        let names = format!("Also called {}.", m.other_names.join(", "));
        // Under the last button, as far down as the line above the footer.
        let above = if Editor::offered(v) {
            OWN_RULES
        } else {
            RULES_BUTTON
        };
        let top = above.bottom() + 18.;
        let room = 548. + l.extra.y - top;
        if room >= 0. {
            paragraph(&names, top, (room / 16.) as usize + 1);
        }
    }
    button(
        STAR,
        if c.favorites[c.selected] {
            "★  Favorite (F1)"
        } else {
            "☆  Add favorite (F1)"
        },
        c.favorites[c.selected],
        false,
    );
    button(RULES_BUTTON, "Read rules (F2)", false, false);
    if Editor::offered(v) {
        button(OWN_RULES, own_rules_label(v), false, false);
    }
}
fn own_rules_label(v: SpecGame) -> &'static str {
    if solgame_app::own_rules::find(v).is_some() {
        "Change your rules (F8)"
    } else {
        "Your own rules (F8)"
    }
}
fn no_games(c: &Catalog) -> &'static str {
    if c.status_unreadable() {
        "Could not read game history"
    } else {
        "No matching games"
    }
}
/// What the player reads instead of games when nothing matches.
fn draw_empty(c: &Catalog) {
    let gallery = c.layout.control(GALLERY);
    let at = |text: &str, y, size, color| words(text, gallery.x + 8., gallery.y + y, size, color);
    at(no_games(c), 50., 21., rgb(palette().ink));
    at(
        "The search or a filter hides every game.",
        78.,
        16.,
        rgb(palette().muted),
    );
}

impl Catalog {
    /// Clears the filters. It sits with the message when no game is left.
    pub(super) fn show_all_button(&self) -> Rect {
        if self.matches.is_empty() {
            let gallery = self.layout.control(GALLERY);
            Rect::new(gallery.x + 8., gallery.y + 96., 211., 47.)
        } else {
            self.layout.control(SHOW_ALL)
        }
    }

    fn draw_show_all(&self) {
        if self.narrowed() {
            button(
                self.layout,
                self.show_all_button(),
                "Show all (F9)",
                true,
                false,
            );
        }
    }
}

/// Hides the part of the last row that reaches below the gallery.
/// Whatever stands under the gallery is drawn after this.
fn cut_last_row(l: PickerLayout) {
    let gallery = l.control(GALLERY);
    let bottom = l.row(l.tiles() - 1).bottom();
    if bottom > gallery.bottom() {
        draw_rectangle(
            gallery.x,
            gallery.bottom(),
            gallery.w,
            bottom - gallery.bottom(),
            rgb(palette().surface),
        );
    }
}

fn compact_draw(c: &Catalog, notice: Option<&str>) {
    let l = c.layout;
    let top = l.upper_left();
    let foot = l.lower_left();
    let control = |r| l.control(r);
    let button = |r, t: &str, active, focused| button(l, r, t, active, focused);
    dialog_style::panel(Rect::new(
        10. + top.x,
        4. + top.y,
        980. + l.extra.x,
        676. + l.extra.y,
    ));
    strong(
        "Game library",
        25. + top.x,
        41. + top.y,
        29.,
        rgb(palette().ink),
    );
    c.draw_search(control(FILTER), "Search (F3)");
    button(control(SORT), c.sort.label(), false, false);
    button(control(SURPRISE), "Surprise (F6)", false, false);
    filter_buttons(c);
    for (i, &id) in c.visible() {
        let r = l.row(i);
        let v = c.games[id];
        let sel = id == c.selected;
        note_game(c, id, r);
        plate(
            r,
            5.,
            rgb(if sel {
                palette().selected
            } else {
                palette().bar
            }),
        );
        if sel {
            draw_rectangle_lines(
                r.x + 1.,
                r.y + 1.,
                r.w - 2.,
                r.h - 2.,
                3.,
                rgb(palette().accent),
            );
        }
        diagram(v, Rect::new(r.x + 6., r.y + 5., 105., r.h - 10.));
        label(
            &format!(
                "{}{}",
                if c.saved[id] { "Saved · " } else { "" },
                found_title(v, &c.query)
            ),
            r.x + 122.,
            r.y + 40.,
            20.,
            r.w - 130.,
            palette().ink,
        );
        label(
            family_name(v.metadata().family),
            r.x + 122.,
            r.y + 71.,
            17.,
            r.w - 130.,
            palette().muted,
        );
    }
    cut_last_row(l);
    if c.matches.is_empty() {
        draw_empty(c);
    }
    let n = c.matches.len();
    let range = if n == 0 {
        "0 games".into()
    } else {
        format!(
            "{}–{} of {n}",
            c.first_visible + 1,
            (c.first_visible + l.capacity()).min(n)
        )
    };
    label(
        &range,
        25. + foot.x,
        453. + foot.y,
        17.,
        445.,
        palette().ink,
    );
    c.draw_show_all();
    button(control(PREV), "Prev", false, false);
    button(control(NEXT), "Next", false, false);
    if n > 0 {
        let v = c.games[c.selected];
        let m = v.metadata();
        label(
            v.title(),
            25. + foot.x,
            506. + foot.y,
            23.,
            940.,
            palette().ink,
        );
        let stats = c
            .stats
            .as_ref()
            .and_then(|s| s.as_ref().ok())
            .map(|s| s.for_variant(v));
        label(
            &format!(
                "{} · {:?} · {} deck(s) · {}",
                family_name(m.family),
                m.difficulty,
                v.spec().decks,
                stats.map_or_else(
                    || "Record unavailable".into(),
                    |s| format!("{} played · {} won", s.played(), s.wins)
                )
            ),
            25. + foot.x,
            544. + foot.y,
            17.,
            940.,
            palette().muted,
        );
        button(
            control(STAR),
            if c.favorites[c.selected] {
                "★ Saved"
            } else {
                "Favorite"
            },
            c.favorites[c.selected],
            false,
        );
        button(control(RULES_BUTTON), "Rules", false, false);
        if Editor::offered(v) {
            button(control(OWN_RULES), "Own rules (F8)", false, false);
        }
    }
    let hint = c.surprise.map(|s| s.message()).unwrap_or(if c.armed {
        c.switch_hint()
    } else if c.save_failed {
        "Favorites could not be saved."
    } else {
        "Tab: focus   Arrows: browse   Enter: play   Esc: close"
    });
    label(
        notice.unwrap_or(hint),
        25. + foot.x,
        594. + foot.y,
        17.,
        945.,
        palette().ink,
    );
    button(control(BACK), "Back", false, false);
    button(
        control(START),
        if c.picking {
            "Add to series (Enter)"
        } else if c.armed {
            "Confirm (Enter)"
        } else {
            "Open game (Enter)"
        },
        n > 0,
        false,
    );
}
pub(super) fn draw(c: &Catalog, notice: Option<&str>) {
    let l = c.layout;
    let top = l.upper_left();
    let foot = l.lower_left();
    let button = |r, t: &str, active, focused| button(l, l.control(r), t, active, focused);
    if l.compact {
        compact_draw(c, notice);
        return;
    }
    dialog_style::panel(Rect::new(
        29. + top.x,
        50. + top.y,
        942. + l.extra.x,
        587. + l.extra.y,
    ));
    strong(
        "Game library",
        50. + top.x,
        91. + top.y,
        29.,
        rgb(palette().ink),
    );
    label(
        &format!("Current: {}", c.current.title()),
        305. + top.x,
        89. + top.y,
        16.,
        DECKS.x - 305. - 12.,
        palette().muted,
    );
    draw_line(
        50. + top.x,
        174. + top.y,
        949. - top.x,
        174. + top.y,
        1.,
        rgb(palette().border),
    );
    strong("Browse", 50. + top.x, 160. + top.y, 17., rgb(palette().ink));
    c.draw_search(l.control(FILTER), "Search games (F3)");
    button(
        SORT,
        &format!("Sort: {} (F7)", c.sort.label()),
        false,
        false,
    );
    button(SURPRISE, "Surprise: unwon (F6)", false, false);
    filter_buttons(c);
    for (i, &id) in c.visible() {
        let v = c.games[id];
        let r = l.row(i);
        let sel = id == c.selected;
        note_game(c, id, r);
        plate(
            r,
            6.,
            rgb(if sel {
                palette().selected
            } else {
                palette().bar
            }),
        );
        if sel {
            draw_rectangle_lines(
                r.x + 1.,
                r.y + 1.,
                r.w - 2.,
                r.h - 2.,
                if c.focus == Focus::Gallery { 3. } else { 2. },
                rgb(palette().accent),
            );
        }
        diagram(v, Rect::new(r.x + 6., r.y + 5., r.w - 12., r.h - 34.));
        label(
            &format!(
                "{}{}",
                if c.saved[id] { "Saved · " } else { "" },
                found_title(v, &c.query)
            ),
            r.x + 9.,
            r.bottom() - 10.,
            19.,
            r.w - 18.,
            palette().ink,
        );
        if c.favorites[id] {
            words("★", r.right() - 19., r.y + 20., 15., rgb(palette().accent));
        }
    }
    cut_last_row(l);
    if c.matches.is_empty() {
        draw_empty(c);
    }
    detail(c);
    let n = c.matches.len();
    let range = if n == 0 {
        "0 games".into()
    } else {
        format!(
            "{}–{} of {} games",
            c.first_visible + 1,
            (c.first_visible + l.capacity()).min(n),
            n
        )
    };
    label(
        &range,
        GALLERY.x + foot.x,
        542. + foot.y,
        14.,
        180.,
        palette().muted,
    );
    c.draw_show_all();
    button(PREV, "◀ Prev", false, false);
    button(NEXT, "Next ▶", false, false);
    draw_line(
        50. + foot.x,
        554. + foot.y,
        949. - foot.x,
        554. + foot.y,
        1.,
        rgb(palette().border),
    );
    let msg = if let Some(s) = c.surprise {
        s.message()
    } else if c.armed {
        c.switch_hint()
    } else if c.save_failed {
        "Favorites changed for now but could not be saved."
    } else {
        "Tab: change area    Arrows: browse    Enter: play    Esc: close"
    };
    label(
        notice.unwrap_or(msg),
        50. + foot.x,
        575. + foot.y,
        15.,
        682.,
        palette().ink,
    );
    button(
        BACK,
        if c.opening { "Back" } else { "Keep playing" },
        false,
        false,
    );
    button(
        START,
        if c.picking {
            "Add to series (Enter)"
        } else if c.armed {
            "Confirm (Enter)"
        } else {
            "Open game (Enter)"
        },
        !c.matches.is_empty(),
        false,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_zones_fit_within_each_thumbnail() {
        for &v in SpecGame::all().iter() {
            let r = Rect::new(10., 10., 112., 62.);
            let map = opening_map(v).expect("every game has an opening map");
            let fit = thumbnail_fit(&map, r);
            assert!(!map.piles().is_empty());
            for pile in map.piles() {
                for &card in &pile.cards {
                    let z = solgame_app::dial::bounds(fit(card), pile.angle);
                    assert!(z.x >= r.x && z.y >= r.y, "{v:?}");
                    assert!(z.right() <= r.right() && z.bottom() <= r.bottom(), "{v:?}");
                }
            }
        }
        let layout = PickerLayout::default();
        for i in 0..layout.capacity() {
            for j in i + 1..layout.capacity() {
                assert!(!layout.row(i).overlaps(&layout.row(j)));
            }
        }
    }
    #[test]
    fn all_games_count_has_its_own_untruncated_rail_space() {
        let c = Catalog::new(SpecGame::DRAW_ONE);
        let (label, count) = c.category(0);
        assert_eq!(label, "All games");
        assert_eq!(count, SpecGame::all().len());
        assert!(count >= 100);
        for compact in [false, true] {
            let l = PickerLayout {
                compact,
                extra: Vec2::ZERO,
            };
            let size = if compact { 18. } else { 15. };
            let digit_width = count.to_string().len() as f32 * size * 0.65;
            let rail = l.rail(0);
            let (count_x, name_w) = count_positions(rail, digit_width);
            assert!(name_w >= 60.);
            assert!(count_x >= rail.x + 10. + name_w + 8.);
            assert!((count_x + digit_width - (rail.right() - 10.)).abs() < 0.01);
        }
    }

    #[test]
    fn search_finds_every_word_in_the_title_or_in_one_other_name() {
        let find = |query| find("Fan’s Garden", &["Old Bed", "New Patch"], query);
        assert_eq!(find(""), Some(Found::ByTitle));
        assert_eq!(find("garden fans"), Some(Found::ByTitle));
        assert_eq!(find("patch"), Some(Found::ByOtherName("New Patch")));
        assert_eq!(find("fans old"), Some(Found::ByOtherName("Old Bed")));
        assert_eq!(find("old patch"), None, "two names do not add up");
    }

    #[test]
    fn library_search_respects_the_filter() {
        let games = || SpecGame::all().iter().enumerate();
        let all = match_indices(games().map(|(i, &v)| (i, v, true)), "klondike");
        let some = match_indices(games().map(|(i, &v)| (i, v, i % 2 == 0)), "klondike");
        assert!(some.len() < all.len());
        assert!(some.iter().all(|i| i % 2 == 0 && all.contains(i)));
    }
}
