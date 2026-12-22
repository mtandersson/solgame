use crate::appearance::{atomic_save, user_config};
use crate::art::{centered, plate, rgb};
use crate::palette::palette;
use crate::variant::{Variant, VARIANTS};
use macroquad::prelude::*;
use solgame_app::history::{History, Variant as NativeVariant};
use std::collections::HashSet;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Read};

mod gallery;
mod layout;
use gallery::*;
pub use layout::Frame;
use layout::Layout as GalleryLayout;
use solgame_app::history::Summary;
use solgame_core::{engine::registry::Family, scoring::Mode};
const MAX_QUERY: usize = 32;

fn search_byte(character: char) -> Option<u8> {
    (character.is_ascii_alphanumeric() || matches!(character, ' ' | '-' | '?'))
        .then_some(character as u8)
}

fn read_favorites(path: &std::path::Path) -> io::Result<Vec<bool>> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid catalog favorites");
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(vec![false; VARIANTS.len()])
        }
        Err(error) => return Err(error),
    };
    if !metadata.is_file() || metadata.len() > 4096 {
        return Err(invalid());
    }
    let mut input = String::new();
    std::fs::File::open(path)?
        .take(4097)
        .read_to_string(&mut input)?;
    if input.len() > 4096 || !input.ends_with('\n') {
        return Err(invalid());
    }
    let mut lines = input.lines();
    if lines.next() != Some("solgame-favorites-v1") {
        return Err(invalid());
    }
    let mut output = vec![false; VARIANTS.len()];
    for line in lines {
        let variant = Variant::from_favorite_key(line).ok_or_else(invalid)?;
        let index = VARIANTS
            .iter()
            .position(|&v| v == variant)
            .ok_or_else(invalid)?;
        if std::mem::replace(&mut output[index], true) {
            return Err(invalid());
        }
    }
    Ok(output)
}

fn save_favorites(path: &std::path::Path, value: &[bool]) -> io::Result<()> {
    // Refuse a known malformed or unreadable destination. The rename publishes
    // atomically, but does not serialize independently racing writers.
    read_favorites(path)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut text = String::from("solgame-favorites-v1\n");
    for (variant, on) in VARIANTS.iter().copied().zip(value.iter().copied()) {
        if on {
            text.push_str(variant.favorite_key());
            text.push('\n');
        }
    }
    atomic_save(path, text.as_bytes())
}

pub const BUTTON: Rect = crate::chrome::Tool::Games.rect();

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Surprise {
    Picked,
    Empty,
    Unreadable,
}

impl Surprise {
    const fn message(self) -> &'static str {
        match self {
            Self::Picked => "Unwon pick highlighted. Enter confirms; Esc cancels.",
            Self::Empty => "No games without a native win match the current filters.",
            Self::Unreadable => "Could not read native win history. No game was picked.",
        }
    }
}

fn unwon_games(
    catalog: impl IntoIterator<Item = Variant>,
    won: &HashSet<NativeVariant>,
) -> Vec<Variant> {
    catalog
        .into_iter()
        .filter(|variant| !won.contains(&variant.history_variant()))
        .collect()
}

// Rejection sampling avoids bias when the range does not divide 2^32.
fn uniform_index(count: usize, mut next: impl FnMut() -> u32) -> Option<usize> {
    let bound = u32::try_from(count).ok().filter(|&count| count != 0)?;
    let reject_below = bound.wrapping_neg() % bound;
    loop {
        let n = next();
        if n >= reject_below {
            return Some((n % bound) as usize);
        }
    }
}

const CONTINUE_SAVED: Rect = Rect::new(267., 354., 252., 45.);
const FRESH: Rect = Rect::new(535., 354., 194., 45.);

pub struct Catalog {
    saved: Vec<bool>,
    choosing: bool,
    pub resume: bool,
    pub slot_error: bool,
    current: Variant,
    pub(crate) opening: bool,
    selected: usize,
    armed: bool,
    /// The tile last clicked and when, to recognise a double-click that starts it.
    last_tile: Option<(usize, f64)>,
    preview: Option<Variant>,
    rules_mode: Mode,
    preview_scroll: crate::rules_help::RulesScroll,
    matches: Vec<usize>,
    first_visible: usize,
    layout: GalleryLayout,
    query: String,
    favorites: Vec<bool>,
    favorites_only: bool,
    recent: Vec<Variant>,
    recent_only: bool,
    focus: Focus,
    family: Option<Family>,
    families: Vec<Family>,
    rail_index: usize,
    sort: Sort,
    stats: Option<Result<Summary, ()>>,
    save_failed: bool,
    surprise: Option<Surprise>,
}

impl Catalog {
    pub fn opening(default: Variant) -> Self {
        let mut picker = Self::new(default);
        picker.opening = true;
        picker
    }

    pub fn new(current: Variant) -> Self {
        let result = user_config("favorites.conf")
            .map_or(Ok(vec![false; VARIANTS.len()]), |path| {
                read_favorites(&path)
            });
        let mut catalog = Self {
            saved: vec![false; VARIANTS.len()],
            choosing: false,
            resume: false,
            slot_error: false,
            current,
            opening: false,
            selected: VARIANTS.iter().position(|v| *v == current).unwrap_or(0),
            armed: false,
            preview: None,
            rules_mode: Mode::Standard,
            preview_scroll: crate::rules_help::RulesScroll::default(),
            matches: (0..VARIANTS.len()).collect(),
            first_visible: 0,
            layout: GalleryLayout::default(),
            query: String::new(),
            favorites: result.unwrap_or(vec![false; VARIANTS.len()]),
            favorites_only: false,
            recent: crate::recent_games::load(),
            recent_only: false,
            focus: Focus::Search,
            family: None,
            families: families(),
            rail_index: 0,
            sort: Sort::Catalog,
            stats: None,
            save_failed: false,
            surprise: None,
            last_tile: None,
        };
        catalog.follow_selection();
        catalog
    }

    fn visible(&self) -> impl Iterator<Item = (usize, &usize)> {
        self.matches
            .iter()
            .skip(self.first_visible)
            .take(self.layout.capacity())
            .enumerate()
    }

    fn row_under_pointer(&self, mouse: Vec2) -> Option<(usize, usize)> {
        self.visible().find_map(|(visible, &index)| {
            self.layout
                .row(visible)
                .contains(mouse)
                .then_some((visible, index))
        })
    }

    fn follow_selection(&mut self) {
        self.first_visible = self
            .first_visible
            .min(self.matches.len().saturating_sub(self.layout.capacity()));
        if let Some(selected) = self
            .matches
            .iter()
            .position(|&index| index == self.selected)
        {
            if selected < self.first_visible {
                self.first_visible = selected;
            } else if selected >= self.first_visible + self.layout.capacity() {
                self.first_visible = selected + 1 - self.layout.capacity();
            }
        }
    }

    fn scroll(&mut self, mouse: Vec2, wheel_y: f32) -> bool {
        let board = self.layout.control(GALLERY);
        if self.matches.len() <= self.layout.capacity()
            || !board.contains(mouse)
            || !wheel_y.is_finite()
            || wheel_y == 0.
        {
            return false;
        }
        let Some(selected) = self
            .matches
            .iter()
            .position(|&index| index == self.selected)
        else {
            return false;
        };
        let last = self.matches.len() - self.layout.capacity();
        self.first_visible = if wheel_y < 0. {
            (self.first_visible + 1).min(last)
        } else {
            self.first_visible.saturating_sub(1)
        };
        let selected = selected.clamp(
            self.first_visible,
            self.first_visible + self.layout.capacity() - 1,
        );
        self.select(self.matches[selected]);
        true
    }

    fn select(&mut self, index: usize) {
        self.selected = index;
        self.follow_selection();
        self.armed = false;
        self.surprise = None;
    }

    fn rebuild(&mut self) {
        let query = self.query.to_ascii_lowercase().replace(['’', '\''], "");
        self.matches = match_indices(
            VARIANTS.iter().enumerate().map(|(i, v)| {
                (
                    i,
                    v.title(),
                    self.family.is_none_or(|f| f == v.metadata().family)
                        && (!self.favorites_only || self.favorites[i])
                        && (!self.recent_only || self.recent.contains(v)),
                )
            }),
            &query,
        );
        match self.sort {
            Sort::Catalog if !self.recent_only => (),
            Sort::Recent | Sort::Catalog => self.matches.sort_by_key(|i| {
                self.recent
                    .iter()
                    .position(|v| *v == VARIANTS[*i])
                    .unwrap_or(usize::MAX)
            }),
            Sort::Name => self.matches.sort_by_key(|i| VARIANTS[*i].title()),
            Sort::Family => self.matches.sort_by_key(|i| {
                (
                    family_name(VARIANTS[*i].metadata().family),
                    VARIANTS[*i].title(),
                )
            }),
            Sort::Played => self.matches.sort_by_key(|i| {
                std::cmp::Reverse(
                    self.stats
                        .as_ref()
                        .and_then(|s| s.as_ref().ok())
                        .map_or(0, |s| {
                            s.for_variant(VARIANTS[*i].history_variant()).played()
                        }),
                )
            }),
        }
        if !self.matches.contains(&self.selected) {
            self.selected = self.matches.first().copied().unwrap_or(0);
        }
        self.follow_selection();
        self.armed = false;
        self.surprise = None;
    }

    fn step(&mut self, forward: bool) {
        if let Some(index) = self
            .matches
            .iter()
            .position(|&index| index == self.selected)
        {
            let count = self.matches.len();
            self.select(self.matches[(index + if forward { 1 } else { count - 1 }) % count]);
        }
    }

    fn choose_filter(&mut self, pos: usize) {
        self.rail_index = pos;
        self.family = self.families.get(pos.wrapping_sub(3)).copied();
        self.favorites_only = pos == 1;
        self.recent_only = pos == 2;
        self.rebuild();
    }

    fn active(&self, i: usize) -> bool {
        match i {
            0 => !self.favorites_only && !self.recent_only && self.family.is_none(),
            1 => self.favorites_only,
            2 => self.recent_only,
            _ => self
                .families
                .get(i - 3)
                .is_some_and(|f| Some(*f) == self.family),
        }
    }
    fn toggle_scope(&mut self, recent: bool) {
        if recent {
            self.recent_only = !self.recent_only;
            self.rail_index = 2;
        } else {
            self.favorites_only = !self.favorites_only;
            self.rail_index = 1;
        }
        self.rebuild();
    }
    fn page(&mut self, next: bool) {
        if self.matches.is_empty() {
            return;
        }
        let relative = self
            .matches
            .iter()
            .position(|&i| i == self.selected)
            .unwrap_or_default()
            .saturating_sub(self.first_visible);
        self.first_visible = if next {
            (self.first_visible + self.layout.capacity())
                .min(self.matches.len().saturating_sub(self.layout.capacity()))
        } else {
            self.first_visible.saturating_sub(self.layout.capacity())
        };
        self.select(self.matches[(self.first_visible + relative).min(self.matches.len() - 1)]);
    }
    fn direction(&mut self, delta: isize) {
        if let Some(i) = self.matches.iter().position(|&id| id == self.selected) {
            let at = i.saturating_add_signed(delta).min(self.matches.len() - 1);
            self.select(self.matches[at]);
        }
    }

    pub fn load_slots(&mut self, mode: Mode) {
        self.rules_mode = mode;
        if crate::view_options::current().autosave {
            self.saved = VARIANTS
                .iter()
                .map(|&v| {
                    solgame_app::resume::Store::for_game(crate::autosave::id(v, mode))
                        .is_ok_and(|s| s.exists())
                })
                .collect();
        }
    }

    fn switch_hint(&self) -> &'static str {
        if self.slot_error {
            "Save failed. Deal kept. Esc returns to play."
        } else if crate::view_options::current().autosave && VARIANTS[self.selected] != self.current
        {
            "Save current progress and switch games?"
        } else {
            "Replace current deal? Confirm to start."
        }
    }

    fn start(&mut self) -> Option<Variant> {
        if self.preview.is_some() || !self.matches.contains(&self.selected) {
            return None;
        }
        if self.opening || self.armed || !crate::appearance::confirm_abandon() {
            Some(VARIANTS[self.selected])
        } else {
            self.armed = true;
            None
        }
    }

    /// Consume every input while in Rules, including clicks on the catalog
    /// underneath. Closing keeps search, filters, and selection untouched.
    fn preview_input(&mut self, open: bool, close: bool) -> bool {
        if self.preview.is_some() {
            if close {
                self.preview = None;
                self.last_tile = None;
            }
            return true;
        }
        if open {
            self.armed = false;
            self.last_tile = None;
            self.surprise = None;
            if self.matches.contains(&self.selected) {
                let variant = VARIANTS[self.selected];
                self.preview = Some(variant);
                self.preview_scroll = crate::rules_help::RulesScroll::for_help(variant);
            }
            return true;
        }
        false
    }

    fn toggle_favorite(&mut self, index: usize) {
        self.favorites[index] = !self.favorites[index];
        self.rebuild();
        self.save_failed = user_config("favorites.conf")
            .is_none_or(|path| save_favorites(&path, &self.favorites).is_err());
    }

    fn arm_surprise(
        &mut self,
        wins: io::Result<HashSet<NativeVariant>>,
        next: impl FnMut() -> u32,
    ) {
        self.armed = false;
        self.surprise = Some(match wins {
            Err(_) => Surprise::Unreadable,
            Ok(won) => {
                let pool = unwon_games(self.matches.iter().map(|&index| VARIANTS[index]), &won);
                if let Some(selected) = uniform_index(pool.len(), next) {
                    if let Some(index) = VARIANTS
                        .iter()
                        .position(|&variant| variant == pool[selected])
                    {
                        self.select(index);
                        self.armed = true;
                        Surprise::Picked
                    } else {
                        Surprise::Empty
                    }
                } else {
                    Surprise::Empty
                }
            }
        });
    }

    fn edit_search(&mut self, backspace: bool, typed: &[u8]) -> bool {
        if self.focus != Focus::Search {
            return false;
        }
        let removed = backspace && self.query.pop().is_some();
        let limit = (MAX_QUERY - self.query.len()).min(typed.len());
        self.query
            .extend(typed[..limit].iter().copied().map(char::from));
        if removed || limit > 0 {
            self.rebuild();
            return true;
        }
        false
    }

    fn resize(&mut self, frame: Frame) {
        if self.layout != frame.layout {
            self.layout = frame.layout;
            self.last_tile = None;
            self.follow_selection();
        }
    }

    pub fn input(
        &mut self,
        frame: Frame,
        cursor: Vec2,
        click: bool,
        history: &io::Result<History>,
    ) -> CatalogAction {
        use KeyCode::*;
        self.resize(frame);
        let mouse = frame.pointer(cursor);
        if self.stats.is_none() {
            self.stats = Some(
                history
                    .as_ref()
                    .map_err(|_| ())
                    .and_then(|h| h.summary().map_err(|_| ())),
            );
        }
        // Macroquad keeps unconsumed characters across frames; drain even on control actions.
        let mut typed = [0_u8; MAX_QUERY];
        let mut typed_len = 0;
        while let Some(character) = get_char_pressed() {
            if let Some((byte, slot)) = search_byte(character).zip(typed.get_mut(typed_len)) {
                *slot = byte;
                typed_len += 1;
            }
        }

        if self.choosing {
            if is_key_pressed(Escape) {
                self.choosing = false;
                self.armed = false;
            } else if is_key_pressed(Enter)
                || is_key_pressed(N)
                || click && (CONTINUE_SAVED.contains(mouse) || FRESH.contains(mouse))
            {
                self.resume = !(is_key_pressed(N) || click && FRESH.contains(mouse));
                self.choosing = false;
                return CatalogAction::Replace(VARIANTS[self.selected]);
            }
            return CatalogAction::KeepOpen;
        }
        let rules_key = is_key_pressed(F2);
        let rules_frame = crate::HelpFrame::new(frame.client());
        if self.preview_input(
            rules_key || (click && self.layout.control(RULES_BUTTON).contains(mouse)),
            rules_key
                || is_key_pressed(Escape)
                || is_key_pressed(F10)
                || rules_frame.clicked_close(cursor, click, true),
        ) {
            if let Some(variant) = self.preview {
                self.preview_scroll.input(
                    crate::active_rules(variant, self.rules_mode),
                    rules_frame.body(),
                );
            }
            return CatalogAction::KeepOpen;
        }

        if is_key_pressed(Escape) || is_key_pressed(F10) {
            return CatalogAction::Close;
        }
        if click && self.layout.control(BACK).contains(mouse) {
            return CatalogAction::Close;
        }
        if is_key_pressed(F6) || (click && self.layout.control(SURPRISE).contains(mouse)) {
            let wins = history
                .as_ref()
                .map_err(|error| io::Error::new(error.kind(), error.to_string()))
                .and_then(History::winning_variants);
            let random = macroquad::rand::RandGenerator::new();
            let seed = std::collections::hash_map::RandomState::new()
                .build_hasher()
                .finish();
            random.srand(seed);
            self.arm_surprise(wins, || random.rand());
            return CatalogAction::KeepOpen;
        }
        if is_key_pressed(F4) {
            self.toggle_scope(true);
            return CatalogAction::KeepOpen;
        }
        if is_key_pressed(F5) {
            self.toggle_scope(false);
            return CatalogAction::KeepOpen;
        }
        if (is_key_pressed(F1) || (click && self.layout.control(STAR).contains(mouse)))
            && self.matches.contains(&self.selected)
        {
            self.toggle_favorite(self.selected);
            return CatalogAction::KeepOpen;
        }
        if is_key_pressed(F7) || (click && self.layout.control(SORT).contains(mouse)) {
            self.sort = self.sort.next();
            self.rebuild();
            return CatalogAction::KeepOpen;
        }
        if click
            && (self.layout.control(PREV).contains(mouse)
                || self.layout.control(NEXT).contains(mouse))
        {
            self.focus = Focus::Gallery;
            self.page(self.layout.control(NEXT).contains(mouse));
            return CatalogAction::KeepOpen;
        }
        if click {
            if self.layout.control(FILTER).contains(mouse) {
                self.focus = Focus::Search;
                self.armed = false;
                self.surprise = None;
                return CatalogAction::KeepOpen;
            }
            if let Some(pos) =
                (0..3 + self.families.len()).find(|&i| self.layout.rail(i).contains(mouse))
            {
                self.focus = Focus::Rail;
                self.choose_filter(pos);
                return CatalogAction::KeepOpen;
            }
            if let Some((_, index)) = self.row_under_pointer(mouse) {
                self.focus = Focus::Gallery;
                self.select(index);
                // A second click on the same tile runs Start once, like Enter.
                let now = get_time();
                if is_double_click(self.last_tile.take(), index, now) {
                    if let Some(action) = self.begin() {
                        return action;
                    }
                } else {
                    self.last_tile = Some((index, now));
                }
                return CatalogAction::KeepOpen;
            }
        }
        if self.scroll(mouse, mouse_wheel().1) {
            return CatalogAction::KeepOpen;
        }
        if is_key_pressed(F3) {
            self.focus = Focus::Search;
            self.armed = false;
            self.surprise = None;
            return CatalogAction::KeepOpen;
        }
        if self.edit_search(is_key_pressed(Backspace), &typed[..typed_len]) {
            return CatalogAction::KeepOpen;
        }
        if is_key_pressed(Tab) {
            self.focus = self
                .focus
                .next(is_key_down(LeftShift) || is_key_down(RightShift));
            self.armed = false;
            return CatalogAction::KeepOpen;
        }
        let arrows = [
            (Down, self.layout.columns() as isize),
            (Up, -(self.layout.columns() as isize)),
            (Right, 1),
            (Left, -1),
        ];
        for (key, delta) in arrows {
            if is_key_pressed(key) {
                if self.focus == Focus::Rail {
                    let pos = self
                        .rail_index
                        .saturating_add_signed(delta.signum())
                        .min(2 + self.families.len());
                    self.choose_filter(pos);
                } else {
                    self.focus = Focus::Gallery;
                    if delta.abs() == 1 {
                        self.step(delta > 0)
                    } else {
                        self.direction(delta);
                    }
                }
                return CatalogAction::KeepOpen;
            }
        }
        for (key, delta) in [
            (PageDown, self.layout.capacity() as isize),
            (PageUp, -(self.layout.capacity() as isize)),
        ] {
            if is_key_pressed(key) {
                self.focus = Focus::Gallery;
                self.page(delta > 0);
                return CatalogAction::KeepOpen;
            }
        }
        if is_key_pressed(Enter) && self.focus == Focus::Rail {
            self.focus = Focus::Gallery;
            return CatalogAction::KeepOpen;
        }
        if self.open_requested(is_key_pressed(Enter), click, mouse) {
            if let Some(action) = self.begin() {
                return action;
            }
        }
        CatalogAction::KeepOpen
    }

    fn open_requested(&self, enter: bool, click: bool, mouse: Vec2) -> bool {
        enter || (click && self.layout.control(START).contains(mouse))
    }

    /// The Start flow shared by Enter, the Open button and a double-click: the
    /// abandon confirmation, then the unfinished-save choice, then the new deal.
    fn begin(&mut self) -> Option<CatalogAction> {
        let variant = self.start()?;
        self.slot_error = false;
        self.resume = false;
        if self.saved[self.selected] {
            self.choosing = true;
            return Some(CatalogAction::KeepOpen);
        }
        Some(CatalogAction::Replace(variant))
    }

    pub fn draw(&mut self, frame: Frame, cursor: Vec2) {
        self.draw_with_notice(frame, cursor, None);
    }

    pub fn draw_with_notice(&mut self, frame: Frame, cursor: Vec2, notice: Option<&str>) {
        self.resize(frame);
        let bounds = frame.bounds();
        push_camera_state();
        set_camera(&frame.camera());
        draw_rectangle(
            bounds.x,
            bounds.y,
            bounds.w,
            bounds.h,
            Color::new(0.03, 0.06, 0.05, 0.76),
        );
        gallery::draw(self, notice);
        if self.choosing {
            draw_rectangle(
                bounds.x,
                bounds.y,
                bounds.w,
                bounds.h,
                Color::new(0., 0., 0., 0.7),
            );
            plate(
                Rect::new(230., 244., 540., 200.),
                12.,
                rgb(palette().surface),
            );
            centered(
                VARIANTS[self.selected].title(),
                500.,
                292.,
                26.,
                rgb(palette().ink),
            );
            centered(
                "New deal replaces this save. Esc goes back.",
                500.,
                328.,
                17.,
                rgb(palette().muted),
            );
            for (r, label) in [
                (CONTINUE_SAVED, "Continue saved deal (Enter)"),
                (FRESH, "New deal (N)"),
            ] {
                plate(r, 5., rgb(palette().button));
                centered(label, r.center().x, r.y + 28., 17., WHITE);
            }
        }
        if self.slot_error {
            plate(Rect::new(180., 303., 640., 66.), 8., rgb(palette().surface));
            centered(
                "Save or restore failed. Your deal and saved file were kept. Esc to return.",
                500.,
                343.,
                16.,
                rgb(palette().ink),
            );
        }
        pop_camera_state();
        if let Some(variant) = self.preview {
            crate::render_rules_dialog(
                variant,
                self.rules_mode,
                None,
                &self.preview_scroll,
                &crate::rules_help::RulesScroll::default(),
                cursor,
                crate::HelpFrame::new(frame.client()),
            );
        }
    }
}

pub enum CatalogAction {
    Close,
    KeepOpen,
    Replace(Variant),
}

/// Two clicks on the same tile within this many seconds start it.
const DOUBLE_CLICK: f64 = 0.4;

fn is_double_click(last: Option<(usize, f64)>, index: usize, now: f64) -> bool {
    last.is_some_and(|(tile, at)| tile == index && (0. ..=DOUBLE_CLICK).contains(&(now - at)))
}

#[cfg(test)]
mod tests;
