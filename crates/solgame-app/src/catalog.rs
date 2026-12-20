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
mod tests {
    fn golf() -> Variant {
        Variant::from_favorite_key("golf-non-wrapping").unwrap()
    }

    use super::*;

    #[test]
    fn question_mark_is_literal_search_text_in_both_pickers() {
        for mut catalog in [
            Catalog::new(Variant::DrawOne),
            Catalog::opening(Variant::DrawOne),
        ] {
            let typed: Vec<_> = "spider?".chars().filter_map(search_byte).collect();
            catalog.focus = Focus::Gallery;
            assert!(!catalog.edit_search(false, &typed));
            assert!(catalog.query.is_empty());
            catalog.focus = Focus::Search;
            assert!(catalog.edit_search(false, &typed));
            assert_eq!(catalog.query, "spider?");
            assert!(catalog.matches.is_empty());
            assert!(catalog.edit_search(true, &[]));
            assert_eq!(catalog.query, "spider");
            assert!(!catalog.matches.is_empty());
            assert_eq!(search_byte('/'), None);
        }
    }

    #[test]
    fn surprise_filters_native_wins_and_arms_the_normal_replace_path() {
        let mut picker = Catalog::new(Variant::FreeCell);
        picker.query = "spider".into();
        picker.rebuild();
        let relaxed = Variant::from_favorite_key("relaxed-spider").unwrap();
        assert!(picker.matches.iter().any(|&i| VARIANTS[i] == relaxed));

        // Use the ordinary Favorites filter to give the scripted draw a stable
        // four-game pool, without narrowing what the real gallery search matches.
        let native_spider = [
            Variant::SpiderOneSuit,
            Variant::SpiderTwoSuit,
            Variant::SpiderFourSuit,
            Variant::Spiderette,
        ];
        picker.favorites = VARIANTS.iter().map(|v| native_spider.contains(v)).collect();
        picker.choose_filter(1);
        assert!(picker
            .matches
            .iter()
            .map(|&i| VARIANTS[i])
            .eq(native_spider));

        // These pools have two or three eligible variants. Six is an accepted
        // draw for both by rejection sampling and picks their first entry.
        let first = || {
            let mut draw = Some(6);
            move || {
                draw.take()
                    .expect("single scripted draw should be accepted")
            }
        };
        picker.arm_surprise(
            Ok([NativeVariant::SpiderOne].into_iter().collect()),
            first(),
        );
        assert_eq!(picker.surprise, Some(Surprise::Picked));
        assert_eq!(VARIANTS[picker.selected], Variant::SpiderTwoSuit);
        // Only a subsequent normal Start accepts the already highlighted pick.
        assert_eq!(picker.start(), Some(Variant::SpiderTwoSuit));

        picker.arm_surprise(
            Ok([NativeVariant::SpiderOne].into_iter().collect()),
            first(),
        );
        assert!(picker.preview_input(true, false));
        assert!(picker.preview_input(false, true));
        assert!(!picker.armed && picker.surprise.is_none());

        let won_old_profiles = [NativeVariant::SpiderOne, NativeVariant::SpiderTwo];
        picker.arm_surprise(Ok(won_old_profiles.into_iter().collect()), first());
        assert_eq!(picker.start(), Some(Variant::SpiderFourSuit));

        picker.arm_surprise(
            Ok(won_old_profiles
                .into_iter()
                .chain([NativeVariant::SpiderFour, NativeVariant::Spiderette])
                .collect()),
            || panic!("empty pool must not draw"),
        );
        assert_eq!(picker.surprise, Some(Surprise::Empty));
        assert!(!picker.armed);

        picker.arm_surprise(Err(io::Error::other("bad history")), || {
            panic!("invalid history must not draw")
        });
        assert_eq!(picker.surprise, Some(Surprise::Unreadable));
        assert!(!picker.armed);
        assert_ne!(Surprise::Empty.message(), Surprise::Unreadable.message());

        for rect in [
            FILTER,
            GalleryLayout::default().rail(1),
            GalleryLayout::default().rail(2),
            START,
            BACK,
            RULES_BUTTON,
        ] {
            assert!(!rect.overlaps(&SURPRISE));
        }
    }

    #[test]
    fn random_index_has_injected_words_and_rejects_a_biased_prefix() {
        let mut words = [0, 5].into_iter();
        assert_eq!(uniform_index(3, || words.next().unwrap()), Some(2));
        assert_eq!(words.next(), None);
        assert_eq!(uniform_index(0, || panic!("zero choices")), None);
    }

    #[test]
    fn library_scopes_search_and_keeps_real_selection_on_sort() {
        let mut picker = Catalog::new(Variant::DrawOne);
        let spider = 3 + picker
            .families
            .iter()
            .position(|&f| f == Family::Spider)
            .unwrap();
        picker.choose_filter(spider);
        assert!(picker
            .matches
            .iter()
            .all(|i| VARIANTS[*i].metadata().family == Family::Spider));
        picker.query = "four".into();
        picker.rebuild();
        assert_eq!(
            picker
                .matches
                .iter()
                .map(|&i| VARIANTS[i])
                .collect::<Vec<_>>(),
            [Variant::SpiderFourSuit]
        );
        picker.query.clear();
        picker.sort = Sort::Name;
        picker.rebuild();
        assert_eq!(VARIANTS[picker.selected], Variant::SpiderFourSuit);
        assert!(picker
            .matches
            .windows(2)
            .all(|pair| VARIANTS[pair[0]].title() <= VARIANTS[pair[1]].title()));
        picker.choose_filter(0);
        assert_eq!(picker.matches.len(), VARIANTS.len());
        assert!(!picker.armed);
    }

    #[test]
    fn narrow_gallery_keeps_selection_reachable_and_hit_targets_disjoint() {
        let mut picker = Catalog::new(Variant::Spiderette);
        for width in [640., 1000.] {
            picker.resize(Frame::new(vec2(
                width,
                if width == 640. { 360. } else { 685. },
            )));
            assert!(picker.visible().any(|(_, &index)| index == picker.selected));
            assert_eq!(picker.layout.columns(), if width < 820. { 2 } else { 3 });
            for i in 0..picker.layout.capacity() {
                let r = picker.layout.row(i);
                assert!(picker.layout.control(GALLERY).contains(r.center()));
                assert!(picker.row_under_pointer(r.center()).is_some());
                for hit in [
                    STAR,
                    RULES_BUTTON,
                    FILTER,
                    BACK,
                    START,
                    SORT,
                    SURPRISE,
                    PREV,
                    NEXT,
                ] {
                    assert!(!r.overlaps(&picker.layout.control(hit)));
                    if picker.layout.compact {
                        assert!(picker.layout.control(hit).h * (360. / 685.) >= 23.);
                    }
                }
            }
        }
        let mut focus = Focus::Search;
        for _ in 0..3 {
            focus = focus.next(false);
        }
        assert!(matches!(focus, Focus::Search));
        assert!(matches!(focus.next(true), Focus::Gallery));
    }

    #[test]
    fn opening_and_in_game_launch_buttons_are_visible_and_hittable_at_common_scales() {
        use macroquad::camera::Camera;

        // Test the reported screen size both as a logical size and as high-DPI
        // backing pixels, plus short, narrow, and unusually wide clients.
        for size in [
            vec2(2048., 1566.),
            vec2(2048., 1566.) / 1.5,
            vec2(2048., 1566.) / 2.,
            vec2(640., 480.),
            vec2(640., 360.),
            vec2(720., 1100.),
            vec2(2390., 510.),
        ] {
            let frame = Frame::new(size);
            let project = |world: Vec2| {
                let clip = frame.camera().matrix().transform_point3(world.extend(0.));
                vec2((clip.x + 1.) * size.x / 2., (1. - clip.y) * size.y / 2.)
            };
            for mut picker in [
                Catalog::opening(Variant::FreeCell),
                Catalog::new(Variant::FreeCell),
            ] {
                picker.resize(frame);
                let launch = picker.layout.control(START);
                let back = picker.layout.control(BACK);
                for rect in [launch, back] {
                    let top = project(rect.point());
                    let bottom = project(vec2(rect.right(), rect.bottom()));
                    assert!(top.x >= 0. && top.y >= 0., "{size:?}: {rect:?}");
                    assert!(
                        bottom.x <= size.x && bottom.y < size.y - 7.,
                        "{size:?}: {rect:?}"
                    );
                    assert!(bottom.y - top.y >= 25., "{size:?}: {rect:?}");
                }
                assert!(!launch.overlaps(&back));
                assert!(!launch.overlaps(&picker.layout.control(RULES_BUTTON)));
                assert!(!launch.overlaps(&picker.layout.control(STAR)));
                assert!(!launch.overlaps(&picker.layout.control(GALLERY)));
                assert!(picker.layout.columns() <= 5);
                let cursor = project(vec2(launch.center().x, launch.bottom() - 3.));
                let mouse = frame.pointer(cursor);
                assert!(picker.open_requested(false, true, mouse));
                assert!(!picker.open_requested(false, false, mouse));
                let back_pointer = frame.pointer(project(back.center()));
                assert!(!picker.open_requested(false, true, back_pointer));
                assert!(picker.open_requested(true, false, back_pointer));
                if picker.opening {
                    assert!(matches!(
                        picker.begin(),
                        Some(CatalogAction::Replace(Variant::FreeCell))
                    ));
                }
            }
        }
        let large = Frame::new(vec2(2048., 1566.)).layout;
        assert_eq!(large.columns(), 5);
        assert!(large.capacity() <= 25);
        assert!(large.row(0).w >= 220. && large.row(0).h >= 140.);
    }

    #[test]
    fn resizing_library_keeps_selection_pages_pointer_and_nested_rules_in_sync() {
        let mut picker = Catalog::opening(Variant::DrawOne);
        picker.rebuild();
        let selected = picker.matches[52];
        picker.select(selected);
        for (width, height) in [
            (640., 360.),
            (1270., 805.),
            (1600., 1040.),
            (720., 1100.),
            (1000., 685.),
        ] {
            let frame = Frame::new(vec2(width, height));
            picker.last_tile = Some((selected, 1.));
            picker.resize(frame);
            assert!(picker.last_tile.is_none());
            assert_eq!(picker.selected, selected);
            let i = picker
                .visible()
                .find(|(_, &index)| index == selected)
                .unwrap()
                .0;
            let rect = picker.layout.row(i);
            assert_eq!(picker.row_under_pointer(rect.center()), Some((i, selected)));
            for n in 0..picker.layout.capacity() {
                let r = picker.layout.row(n);
                let gallery = picker.layout.control(GALLERY);
                assert!(gallery.contains(r.center()));
                assert!(r.bottom() <= gallery.bottom() + 0.01);
                for control in [NEXT, PREV, START, RULES_BUTTON] {
                    assert!(!r.overlaps(&picker.layout.control(control)));
                }
            }
            let at = picker.matches.iter().position(|&i| i == selected).unwrap();
            picker.direction(picker.layout.columns() as isize);
            assert_eq!(
                picker.selected,
                picker.matches[at + picker.layout.columns()]
            );
            picker.select(selected);
            let before = picker.first_visible;
            picker.page(true);
            assert!(picker.first_visible >= before);
            assert!(picker.visible().any(|(_, &i)| i == picker.selected));
            picker.select(selected);

            assert!(picker.preview_input(true, false));
            assert_eq!(picker.preview, Some(VARIANTS[selected]));
            assert!(picker.start().is_none());
            picker.resize(Frame::new(vec2(width + 10., height + 5.)));
            assert_eq!(picker.preview, Some(VARIANTS[selected]));
            assert!(picker.preview_input(false, true));
            assert_eq!(picker.selected, selected);
        }
    }

    #[test]
    fn keyboard_filter_commands_combine_and_page_moves_entire_view() {
        let mut c = Catalog::new(Variant::Spiderette);
        c.choose_filter(0);
        c.selected = c.matches[0];
        c.follow_selection();
        c.page(true);
        assert!(c.first_visible > 1);
        c.page(false);
        assert_eq!(c.first_visible, 0);
        c.toggle_scope(false);
        c.toggle_scope(true);
        assert!(c.favorites_only && c.recent_only);
        c.toggle_scope(false);
        assert!(!c.favorites_only && c.recent_only);
    }
    #[test]
    fn visible_variant_rows_fit_before_catalog_controls() {
        let layout = GalleryLayout::default();
        for index in 0..layout.capacity() {
            let item = layout.row(index);
            assert!(item.bottom() < START.y);
            assert!(!item.overlaps(&RULES_BUTTON));
            if index + 1 < layout.capacity() {
                assert!(!item.overlaps(&layout.row(index + 1)));
            }
        }
    }

    #[test]
    fn golf_search_keeps_rush_and_classic_identities_separate() {
        let mut picker = Catalog::new(golf());
        picker.query = "golf".into();
        picker.rebuild();
        let games: Vec<_> = picker.matches.iter().map(|&i| VARIANTS[i]).collect();
        assert!(games.contains(&golf()));
        let rush = games
            .into_iter()
            .find(|game| game.spec().id.as_str() == "golf-rush")
            .unwrap();
        assert_eq!(golf().favorite_key(), "golf-non-wrapping");
        assert_eq!(Variant::from_favorite_key("golf"), Some(golf()));
        assert_eq!(golf().spec().id.as_str(), "golf-non-wrapping");
        assert_ne!(rush.checkpoint_profile(), golf().checkpoint_profile());
        assert_ne!(rush.history_variant(), golf().history_variant());
    }

    #[test]
    fn catalog_scroll_hit_window_follows_selection_and_clamps_after_filtering() {
        let mut catalog = Catalog::new(Variant::DrawOne);
        let last = VARIANTS.len() - 1;
        let bottom = catalog.layout.row(catalog.layout.capacity() - 1);
        let hit = vec2(bottom.x + 5., bottom.y + 5.);
        assert_eq!(
            catalog.row_under_pointer(hit),
            Some((catalog.layout.capacity() - 1, catalog.layout.capacity() - 1))
        );
        assert!(!catalog.scroll(vec2(0., 0.), -1.));
        for _ in 0..VARIANTS.len() {
            assert!(catalog.scroll(hit, -1.));
        }
        assert_eq!(
            catalog.first_visible,
            VARIANTS.len() - catalog.layout.capacity()
        );
        assert_eq!(
            catalog.row_under_pointer(hit),
            Some((catalog.layout.capacity() - 1, last))
        );
        let (_, selected) = catalog.row_under_pointer(hit).unwrap();
        catalog.select(selected);
        catalog.step(true);
        assert_eq!(catalog.first_visible, 0);
        assert_eq!(catalog.selected, 0);
        catalog.step(false);
        assert_eq!(
            catalog.row_under_pointer(hit),
            Some((catalog.layout.capacity() - 1, last))
        );
        let baker = VARIANTS.iter().position(|v| *v == Variant::Bakers).unwrap();
        catalog.query = "Baker's Game".into();
        catalog.rebuild();
        let king_only = VARIANTS
            .iter()
            .position(|v| {
                v.spec().id.as_str() == solgame_core::engine::cell_games::KING_ONLY_BAKERS
            })
            .unwrap();
        assert_eq!(catalog.matches, [baker, king_only]);
        assert_eq!(catalog.first_visible, 0);
        assert!(catalog.row_under_pointer(hit).is_none());
        assert!(!catalog.scroll(hit, 1.));
        let top = catalog.layout.row(0);
        assert_eq!(
            catalog.row_under_pointer(vec2(top.x + 5., top.y + 5.)),
            Some((0, baker))
        );
    }

    #[test]
    fn rules_preview_consumes_input_and_preserves_filters_but_disarms_start() {
        let mut catalog = Catalog::new(Variant::DrawThree);
        catalog.recent = vec![Variant::DrawThree, Variant::DrawOne];
        catalog.recent_only = true;
        catalog.favorites[0] = true;
        catalog.favorites[1] = true;
        catalog.favorites_only = true;
        catalog.query = "klondike".to_owned();
        catalog.rebuild();
        assert_eq!(catalog.selected, 1);
        assert!(catalog.start().is_none());
        assert!(catalog.armed);
        assert!(catalog.preview_input(true, false));
        assert_eq!(catalog.preview, Some(Variant::DrawThree));
        assert!(!catalog.armed);
        assert!(catalog.preview_input(false, false));
        assert!(catalog.start().is_none());
        assert!(catalog.preview_input(false, true));
        assert_eq!(catalog.preview, None);
        assert_eq!(catalog.matches, [1, 0]);
        assert_eq!(catalog.selected, 1);
        assert_eq!(catalog.query, "klondike");
        assert!(catalog.recent_only && catalog.favorites_only);
        assert!(catalog.start().is_none());
        assert_eq!(catalog.start(), Some(Variant::DrawThree));
        assert!(!RULES_BUTTON.overlaps(&BACK) && !RULES_BUTTON.overlaps(&START));
    }

    #[test]
    fn rules_dialog_captures_selected_aces_up_in_both_pickers() {
        for opening in [false, true] {
            let mut catalog = if opening {
                Catalog::opening(Variant::DrawThree)
            } else {
                Catalog::new(Variant::DrawThree)
            };
            catalog.query = "aces up".into();
            catalog.rebuild();
            let index = catalog.matches[0];
            catalog.select(index);
            let selected = VARIANTS[index];
            assert_eq!(selected.title(), "Aces Up");
            let first_visible = catalog.first_visible;
            let focus = catalog.focus;
            catalog.last_tile = Some((index, 1.));
            // F2 describes both directions; the initial press only opens.
            assert!(catalog.preview_input(true, true));
            assert_eq!(catalog.preview, Some(selected));
            assert_eq!(catalog.current, Variant::DrawThree);
            assert!(catalog.last_tile.is_none());
            assert!(catalog.preview_scroll.has_board_guide());
            assert!(catalog.start().is_none());
            let rules = crate::active_rules(selected, Mode::Standard);
            assert!(rules.objective.contains("48 cards"));
            assert!(rules.moves[0].contains("Ace ranks above King"));
            assert!(catalog.preview_input(false, true));
            assert!(catalog.preview.is_none() && catalog.last_tile.is_none());
            assert_eq!(catalog.first_visible, first_visible);
            assert_eq!(catalog.selected, index);
            assert_eq!(catalog.query, "aces up");
            assert!(catalog.focus == focus);
        }
    }

    #[test]
    fn shared_rules_accept_every_picker_variant_with_or_without_a_board_guide() {
        let mut catalog = Catalog::new(Variant::DrawOne);
        for (index, &variant) in VARIANTS.iter().enumerate() {
            catalog.selected = index;
            assert!(catalog.preview_input(true, false));
            assert_eq!(catalog.preview, Some(variant));
            let rules = crate::active_rules(variant, Mode::Standard);
            assert!(!rules.objective.is_empty() && !rules.layout.is_empty());
            assert!(!rules.moves.is_empty() && !rules.stock.is_empty() && !rules.tip.is_empty());
            assert_eq!(
                catalog.preview_scroll.has_board_guide(),
                crate::help_map::Map::opening(variant).is_some(),
                "{}",
                variant.title()
            );
            assert!(catalog.preview_input(false, true));
        }
    }

    #[test]
    fn previews_cover_each_variant_and_its_distinctive_rule() {
        let cases = [
            (Variant::DrawOne, "turn one card"),
            (Variant::DrawThree, "turn up to three"),
            (Variant::FreeCell, "reserve cells start empty"),
            (Variant::SpiderOneSuit, "both decks use one suit"),
            (Variant::Pyramid, "remove an exposed king"),
            (Variant::SpiderTwoSuit, "hearts and spades each appear"),
            (Variant::SpiderFourSuit, "two decks are split"),
            (Variant::Thoughtful, "stock remains hidden"),
            (Variant::Whitehead, "same-suit descending groups"),
            (Variant::Easthaven, "final row of three"),
            (Variant::Yukon, "opposite colour"),
            (Variant::Russian, "lower in the same suit"),
            (Variant::Bakers, "build down in one suit"),
            (Variant::EightOff, "four of eight reserve"),
            (Variant::Seahaven, "first two of four reserve"),
            (Variant::Spiderette, "final three cards"),
        ];
        assert_eq!(
            cases.map(|(variant, _)| variant)[..],
            VARIANTS[..cases.len()]
        );
        let golf_case = (golf(), "ace and king cannot follow each other");
        for (variant, distinctive) in cases.into_iter().chain([golf_case]) {
            let mut catalog = Catalog::new(variant);
            assert!(catalog.preview_input(true, false));
            assert_eq!(catalog.preview, Some(variant));
            let rules = variant.metadata().rules;
            let chapters = [rules.layout, rules.objective, rules.stock, rules.tip];
            assert!(chapters.iter().all(|chapter| !chapter.is_empty()));
            assert!(
                chapters
                    .into_iter()
                    .chain(rules.moves.iter().copied())
                    .any(|rule| rule.to_lowercase().contains(distinctive)),
                "{}: no rule mentions {distinctive}",
                variant.title(),
            );
        }
        let mut catalog = Catalog::new(Variant::Pyramid);
        catalog.query = "unmatched".to_owned();
        catalog.rebuild();
        assert!(catalog.preview_input(true, false));
        assert_eq!(catalog.preview, None);
    }

    #[test]
    fn recent_view_keeps_order_and_combines_search_and_favorites() {
        let mut catalog = Catalog::new(Variant::DrawOne);
        catalog.recent = vec![Variant::Pyramid, Variant::DrawThree, Variant::DrawOne];
        catalog.recent_only = true;
        catalog.favorites[0] = true;
        catalog.favorites[4] = true;
        catalog.rebuild();
        assert_eq!(catalog.matches, [4, 1, 0]);
        catalog.favorites_only = true;
        catalog.rebuild();
        assert_eq!(catalog.matches, [4, 0]);
        catalog.query = "klondike".to_owned();
        catalog.rebuild();
        assert_eq!(catalog.matches, [0]);
        // Selecting or arming does not add a recent entry.
        assert!(catalog.start().is_none());
        assert_eq!(
            catalog.recent,
            [Variant::Pyramid, Variant::DrawThree, Variant::DrawOne]
        );
        for rect in [FILTER, GalleryLayout::default().rail(1)] {
            assert!(!rect.overlaps(&GalleryLayout::default().rail(2)));
        }
    }

    #[test]
    fn favorites_round_trip_without_overwriting_bad_data() -> std::io::Result<()> {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("solgame-favorites-{}-{nonce}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let result = (|| {
            let path = dir.join("favorites.conf");
            assert_eq!(read_favorites(&path)?, vec![false; VARIANTS.len()]);
            let favorites: Vec<bool> = VARIANTS
                .iter()
                .map(|variant| matches!(variant, Variant::DrawOne | Variant::SpiderOneSuit))
                .collect();
            std::fs::write(&path, "solgame-favorites-v1\nklondike-one\nspider-one\n")?;
            assert_eq!(read_favorites(&path)?, favorites);
            save_favorites(&path, &favorites)?;
            assert_eq!(read_favorites(&path)?, favorites);
            let all = vec![true; VARIANTS.len()];
            save_favorites(&path, &all)?;
            assert_eq!(read_favorites(&path)?, all);
            for corrupt in [b"invalid".to_vec(), vec![b'x'; 4097]] {
                std::fs::write(&path, &corrupt)?;
                assert_eq!(
                    save_favorites(&path, &favorites).unwrap_err().kind(),
                    io::ErrorKind::InvalidData
                );
                assert_eq!(std::fs::read(&path)?, corrupt);
            }
            let nonregular = dir.join("not-a-file");
            std::fs::create_dir(&nonregular)?;
            assert_eq!(
                read_favorites(&nonregular).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(
                save_favorites(&nonregular, &favorites).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert!(nonregular.is_dir());
            #[cfg(unix)]
            {
                save_favorites(&dir.join("regular.conf"), &favorites)?;
                let link = dir.join("symlink.conf");
                std::os::unix::fs::symlink(dir.join("regular.conf"), &link)?;
                assert_eq!(
                    read_favorites(&link).unwrap_err().kind(),
                    io::ErrorKind::InvalidData
                );
                assert_eq!(
                    save_favorites(&link, &favorites).unwrap_err().kind(),
                    io::ErrorKind::InvalidData
                );
                assert!(std::fs::symlink_metadata(&link)?.is_symlink());
            }
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }

    #[test]
    fn filter_disarms_confirmation_and_cannot_start_empty_results() {
        let mut picker = Catalog::new(Variant::DrawOne);
        assert!(picker.start().is_none());
        picker.query = "sPiDer suit".into();
        picker.rebuild();
        assert_eq!(picker.matches, vec![3, 5, 6]);
        assert!(picker.start().is_none());
        assert_eq!(picker.start(), Some(Variant::SpiderOneSuit));
        picker.query = "missing".into();
        picker.rebuild();
        assert!(picker.matches.is_empty());
        assert!(picker.start().is_none());
        assert_eq!(picker.current, Variant::DrawOne);
    }

    #[test]
    fn current_attempt_selected_and_replacement_requires_confirmation() {
        let mut catalog = Catalog::new(Variant::DrawThree);
        assert!(catalog.start().is_none());
        assert_eq!(catalog.start(), Some(Variant::DrawThree));
        // Every other entry, wrapping around, needs one press to select and one to start.
        for &next in VARIANTS[2..].iter().chain(&VARIANTS[..1]) {
            catalog.step(true);
            assert!(catalog.start().is_none());
            assert_eq!(catalog.start(), Some(next));
        }
        assert_eq!(catalog.current, Variant::DrawThree);
    }

    #[test]
    fn classic_stock_variants_search_preview_and_launch_from_opening_picker() {
        use solgame_core::engine::forty_thieves::{
            DIPLOMAT, LIMITED, LUCAS, MARIA, NAPOLEONS_SHOULDER,
        };

        let mut picker = Catalog::opening(Variant::DrawOne);
        let mut table = crate::Table::new(0);
        let (mut free, mut spider, mut pyramid) = (None, None, None);
        for (name, id) in [
            ("limited", LIMITED),
            ("lucas", LUCAS),
            ("maria", MARIA),
            ("napoleons shoulder", NAPOLEONS_SHOULDER),
            ("diplomat", DIPLOMAT),
        ] {
            picker.query = name.into();
            picker.rebuild();
            assert_eq!(picker.matches.len(), 1, "{name}");
            assert!(picker.preview_input(true, false));
            let preview = picker.preview.unwrap();
            assert!(crate::active_rules(preview, Mode::Standard)
                .objective
                .contains("104"));
            assert!(picker.preview_input(false, true));
            let chosen = picker.start().unwrap();
            assert_eq!(chosen, preview);
            crate::replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
            assert_eq!(
                table.forty.as_ref().unwrap().game.deal_id().game.as_str(),
                id
            );
        }
    }

    #[test]
    fn four_suit_catalog_save_continue_and_history_replay_share_one_profile() -> io::Result<()> {
        use crate::{
            accept_checkpoint, launch_deal, replace_catalog_deal, CheckpointCommand,
            PreparedCheckpoint, SpiderSpot, Table, Zone,
        };
        use solgame_app::{
            history::{Attempt, Deal},
            resume::{Profile, Store},
            spider_game::SpiderProfile,
        };
        use solgame_core::DrawProfile;

        let mut picker = Catalog::new(Variant::DrawThree);
        picker.recent_only = false;
        picker.favorites_only = false;
        picker.query = "spider four".into();
        picker.rebuild();
        assert_eq!(picker.matches.len(), 1);
        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(Variant::SpiderFourSuit));
        picker.preview_input(false, true);
        assert!(picker.start().is_none());
        let chosen = picker.start().unwrap();

        let mut table = Table::with_draw_profile(41, DrawProfile::Three);
        let mut free = None;
        let mut spider = None;
        let mut pyramid = None;
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
        let current = spider.as_mut().unwrap();
        assert_eq!(current.game.profile(), SpiderProfile::FourSuit);
        assert_eq!(current.game.seed(), 42);
        assert!(current.activate_for_dealing(SpiderSpot(Zone::Stock, 0)));
        let landed = current.game.columns().to_vec();
        let checkpoint = current.checkpoint()?;
        assert_eq!(checkpoint.profile, Profile::SpiderFour);
        let root =
            std::env::temp_dir().join(format!("solgame-four-route-{:?}", checkpoint.attempt));
        let store = Store::new(root.join("checkpoint"));
        let history = Ok(History::new(root.join("history")));
        let result = (|| {
            store.save(&checkpoint)?;
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                Profile::FreeCell,
                901,
            );
            let mut pending = solgame_app::host::Dialogs::new(solgame_app::host::WindowId(1));
            assert!(!accept_checkpoint(&mut pending, CheckpointCommand::Resume));
            assert!(free.is_some());
            assert!(accept_checkpoint(&mut pending, CheckpointCommand::Resume));
            PreparedCheckpoint::load(&store, &history, false)
                .unwrap()
                .install(&mut table, &mut free, &mut spider, &mut pyramid);
            let restored = spider.as_mut().unwrap();
            assert!(free.is_none());
            assert_eq!(restored.game.profile(), SpiderProfile::FourSuit);
            assert_eq!(restored.game.columns(), &landed);
            assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
            let (attempt, progress) = restored.attempt_state();
            let progress = progress.unwrap();
            assert_eq!(progress.deal.variant, NativeVariant::SpiderFour);
            assert_eq!(progress.moves, 1);
            restored.undo();
            assert!(restored.checkpoint()?.actions.is_empty());
            assert_eq!(restored.game.stock_len(), 50);

            // A recorded-win fixture exercises the same F5 selection and launch path.
            let mut completed = Attempt::resume_unwon(
                attempt,
                Deal {
                    variant: NativeVariant::SpiderFour,
                    shuffle_version: checkpoint.shuffle_version,
                    seed: 42,
                },
                5000,
            );
            let win = completed.won(80);
            let history_ref = history.as_ref().unwrap();
            assert!(history_ref.record(win)?);
            assert!(!history_ref.record(completed.won(81))?);
            assert!(PreparedCheckpoint::load(&store, &history, false).is_err());
            let stats = history_ref.summary()?;
            assert_eq!(stats.for_variant(NativeVariant::SpiderFour).wins, 1);
            assert_eq!(stats.for_variant(NativeVariant::SpiderTwo).wins, 0);
            let wins = history_ref.recent()?;
            let mut replay = crate::history_replay::Selection::default();
            assert!(replay.request(&wins).is_none());
            let (profile, seed) = replay.request(&wins).unwrap();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
            let replayed = spider.as_ref().unwrap();
            assert_eq!(replayed.game.profile(), SpiderProfile::FourSuit);
            assert_eq!(replayed.game.seed(), 42);
            assert_eq!(replayed.game.stock_len(), 50);
            assert_ne!(replayed.checkpoint()?.attempt, checkpoint.attempt);
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(root))
    }

    #[test]
    fn thoughtful_catalog_restore_rules_and_history_keep_the_same_profile() -> io::Result<()> {
        use crate::{
            command, launch_deal, replace_catalog_deal, Action, PreparedCheckpoint, Table,
        };
        use solgame_app::{
            history::{Attempt, Deal},
            resume::{Profile, Store},
        };
        use solgame_core::DrawProfile;

        let mut picker = Catalog::new(Variant::DrawOne);
        picker.recent_only = false;
        picker.favorites_only = false;
        picker.query = "thoughtful".into();
        picker.rebuild();
        assert_eq!(picker.matches.len(), 1);
        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(Variant::Thoughtful));
        picker.preview_input(false, true);
        assert!(picker.start().is_none());
        let chosen = picker.start().unwrap();

        let mut table = Table::with_draw_profile(4, DrawProfile::One);
        let mut free = None;
        let mut spider = None;
        let mut pyramid = None;
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
        assert!(table.game.is_thoughtful());
        assert_eq!(table.game.draw_profile(), DrawProfile::Three);
        assert_eq!(table.game.seed(), 5);
        assert!((0..7).all(|column| table.game.column(column).iter().all(|card| card.face_up)));

        let mut confirm = None;
        assert!(!command(&mut table, Action::Rules, &mut confirm));
        assert!(confirm.is_none());
        assert!(!command(&mut table, Action::Restart, &mut confirm));
        assert!(command(&mut table, Action::Restart, &mut confirm));
        assert!(table.game.is_thoughtful());
        assert_eq!(table.game.seed(), 5);

        table.draw();
        assert_eq!(table.game.waste().len(), 3);
        let checkpoint = table.save()?;
        assert_eq!(checkpoint.deal.game.as_str(), "thoughtful");
        let dir =
            std::env::temp_dir().join(format!("solgame-thoughtful-route-{:?}", checkpoint.attempt));
        let store = Store::new(dir.join("checkpoint"));
        let history = Ok(History::new(dir.join("history")));
        let result = (|| {
            store.save_generic(&checkpoint)?;
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                Profile::FreeCell,
                901,
            );
            assert!(free.is_some());
            PreparedCheckpoint::load(&store, &history, false)
                .unwrap()
                .install(&mut table, &mut free, &mut spider, &mut pyramid);
            assert!(free.is_none());
            assert!(table.game.is_thoughtful());
            assert_eq!(table.save()?.attempt, checkpoint.attempt);
            assert_eq!(table.game.waste().len(), 3);
            let (_, progress) = table.attempt_state();
            assert_eq!(progress.unwrap().deal.variant, NativeVariant::Thoughtful);
            table.undo();
            assert!(table.game.waste().is_empty());

            let history_ref = history.as_ref().unwrap();
            let win = Attempt::resume_unwon(
                solgame_app::history::AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
                Deal {
                    variant: NativeVariant::Thoughtful,
                    shuffle_version: checkpoint.deal.shuffle_revision,
                    seed: 5,
                },
                5000,
            )
            .won(82);
            assert!(history_ref.record(win)?);
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::Thoughtful)
                    .wins,
                1
            );
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::KlondikeDrawThree)
                    .wins,
                0
            );
            let wins = history_ref.recent()?;
            let mut replay = crate::history_replay::Selection::default();
            assert!(replay.request(&wins).is_none());
            let (profile, seed) = replay.request(&wins).unwrap();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
            assert!(table.game.is_thoughtful());
            assert_eq!(table.game.seed(), 5);
            assert_ne!(table.save()?.attempt, checkpoint.attempt);
            assert!(!command(&mut table, Action::New, &mut confirm));
            assert!(command(&mut table, Action::New, &mut confirm));
            assert!(table.game.is_thoughtful());
            assert_eq!(table.game.seed(), 6);
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }

    #[test]
    fn whitehead_catalog_restore_rules_and_history_keep_the_same_profile() -> io::Result<()> {
        use crate::{
            command, launch_deal, replace_catalog_deal, Action, PreparedCheckpoint, Table,
        };
        use solgame_app::{
            history::{Attempt, Deal},
            resume::{Profile, Store},
        };
        use solgame_core::DrawProfile;

        let mut picker = Catalog::new(Variant::DrawOne);
        picker.recent_only = false;
        picker.favorites_only = false;
        picker.query = "whitehead".into();
        picker.rebuild();
        assert_eq!(picker.matches.len(), 1);
        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(Variant::Whitehead));
        picker.preview_input(false, true);
        assert!(picker.start().is_none());
        let chosen = picker.start().unwrap();

        let mut table = Table::with_draw_profile(4, DrawProfile::One);
        let mut free = None;
        let mut spider = None;
        let mut pyramid = None;
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
        assert!(table.game.is_whitehead());
        assert_eq!(table.game.draw_profile(), DrawProfile::One);
        assert_eq!(table.game.seed(), 5);
        assert!((0..7).all(|column| table.game.column(column).iter().all(|card| card.face_up)));

        let mut confirm = None;
        assert!(!command(&mut table, Action::Rules, &mut confirm));
        assert!(confirm.is_none());
        assert!(!command(&mut table, Action::Restart, &mut confirm));
        assert!(command(&mut table, Action::Restart, &mut confirm));
        assert!(table.game.is_whitehead());
        assert_eq!(table.game.seed(), 5);

        // Seed five has J♣ facing Q♦ and A♥ facing 2♥ in adjacent piles.
        let spot = crate::Spot::Column;
        table.activate(spot(0, 0));
        table.activate(spot(4, 4));
        assert_eq!(table.game.move_count(), 0);
        table.cancel();
        table.activate(spot(2, 2));
        table.activate(spot(3, 3));
        assert_eq!(table.game.move_count(), 1);
        assert!(crate::klondike_held(&table, spot(3, 3), Vec2::ZERO).is_some());
        table.draw();
        assert_eq!(table.game.waste().len(), 1);
        let checkpoint = table.save()?;
        assert_eq!(checkpoint.deal.game.as_str(), "whitehead");
        let dir =
            std::env::temp_dir().join(format!("solgame-whitehead-route-{:?}", checkpoint.attempt));
        let store = Store::new(dir.join("checkpoint"));
        let history = Ok(History::new(dir.join("history")));
        let result = (|| {
            store.save_generic(&checkpoint)?;
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                Profile::FreeCell,
                901,
            );
            assert!(free.is_some());
            PreparedCheckpoint::load(&store, &history, false)
                .unwrap()
                .install(&mut table, &mut free, &mut spider, &mut pyramid);
            assert!(free.is_none());
            assert!(table.game.is_whitehead());
            assert_eq!(table.save()?.attempt, checkpoint.attempt);
            assert_eq!(table.game.waste().len(), 1);
            let (_, progress) = table.attempt_state();
            assert_eq!(progress.unwrap().deal.variant, NativeVariant::Whitehead);
            table.undo();
            assert!(table.game.waste().is_empty());
            assert_eq!(table.game.column(3).len(), 5);
            table.undo();
            assert_eq!(table.game.column(3).len(), 4);
            for _ in 0..24 {
                table.draw();
            }
            assert_eq!(table.game.stock_len(), 0);
            let before = table.game.clone();
            table.draw();
            assert_eq!(table.game, before);

            let history_ref = history.as_ref().unwrap();
            let win = Attempt::resume_unwon(
                solgame_app::history::AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
                Deal {
                    variant: NativeVariant::Whitehead,
                    shuffle_version: checkpoint.deal.shuffle_revision,
                    seed: 5,
                },
                5000,
            )
            .won(82);
            assert!(history_ref.record(win)?);
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::Whitehead)
                    .wins,
                1
            );
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::KlondikeDrawOne)
                    .wins,
                0
            );
            let wins = history_ref.recent()?;
            let mut replay = crate::history_replay::Selection::default();
            assert!(replay.request(&wins).is_none());
            let (profile, seed) = replay.request(&wins).unwrap();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
            assert!(table.game.is_whitehead());
            assert_eq!(table.game.seed(), 5);
            assert_ne!(table.save()?.attempt, checkpoint.attempt);
            assert!(!command(&mut table, Action::New, &mut confirm));
            assert!(command(&mut table, Action::New, &mut confirm));
            assert!(table.game.is_whitehead());
            assert_eq!(table.game.seed(), 6);
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }
    #[test]
    fn easthaven_routes_stock_to_tableau_and_preserves_catalog_save_and_replay() -> io::Result<()> {
        use crate::{
            command, hit, klondike_top_spots, launch_deal, play_keys, replace_catalog_deal, slot,
            Action, DealMotion, PreparedCheckpoint, Spot, Table,
        };
        use solgame_app::{
            history::{Attempt, Deal},
            resume::{Profile, Store},
        };

        let mut picker = Catalog::new(Variant::DrawOne);
        picker.recent_only = false;
        picker.favorites_only = false;
        picker.query = "easthaven".into();
        picker.rebuild();
        assert_eq!(picker.matches.len(), 1);
        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(Variant::Easthaven));
        picker.preview_input(false, true);
        assert!(picker.start().is_none());
        let chosen = picker.start().unwrap();

        let mut table = Table::new(3);
        let mut free = None;
        let mut spider = None;
        let mut pyramid = None;
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
        assert!(table.game.is_easthaven());
        assert_eq!(table.game.seed(), 4);
        let opening: Vec<_> = (0..7).map(|c| table.game.column(c).len()).collect();
        assert_eq!(opening, [3; 7]);
        let mut motion = DealMotion::default();
        motion.begin(false);
        assert!(motion.active());
        // The layout draws the 21 opening cards in the same row-major order as the deal.
        assert_eq!(DealMotion::rank(&opening, 0, 0), 0);
        assert_eq!(DealMotion::rank(&opening, 6, 2), 20);
        assert!(!klondike_top_spots(&table.game).any(|spot| spot == Spot::Waste));
        let waste = slot(Spot::Waste);
        assert_eq!(hit(&table, vec2(waste.x + 5., waste.y + 5.)), None);
        table.change_pile(1);
        assert!(matches!(table.focus, Spot::Base(_)));
        table.change_pile(-1);
        assert_eq!(table.focus, Spot::Stock);

        let mut confirm = None;
        assert!(!command(&mut table, Action::Rules, &mut confirm));
        assert!(confirm.is_none());
        for width in [7, 7, 7, 7, 3] {
            let from = table.game.stock_len();
            assert!(play_keys(&mut table, |key| key == KeyCode::D, false).handled());
            assert_eq!(table.game.stock_len(), from - width);
            assert!(table.game.waste().is_empty());
        }
        let board = table.game.clone();
        let checkpoint = table.save()?;
        assert_eq!(checkpoint.deal.game.as_str(), "easthaven");
        assert_eq!(checkpoint.actions.len(), 5);
        let dir =
            std::env::temp_dir().join(format!("solgame-easthaven-route-{:?}", checkpoint.attempt));
        let store = Store::new(dir.join("checkpoint"));
        let history = Ok(History::new(dir.join("history")));
        let result = (|| {
            store.save_generic(&checkpoint)?;
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                Profile::FreeCell,
                901,
            );
            assert!(free.is_some());
            PreparedCheckpoint::load(&store, &history, false)
                .unwrap()
                .install(&mut table, &mut free, &mut spider, &mut pyramid);
            assert!(free.is_none());
            assert_eq!(table.game, board);
            assert_eq!(table.save()?.attempt, checkpoint.attempt);
            assert_eq!(table.history_deal().variant, NativeVariant::Easthaven);
            table.undo();
            assert_eq!(table.game.stock_len(), 3);
            table.activate(Spot::Stock);
            assert_eq!(table.game, board);

            let history_ref = history.as_ref().unwrap();
            let seeded_record = Attempt::resume_unwon(
                solgame_app::history::AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
                Deal {
                    variant: NativeVariant::Easthaven,
                    shuffle_version: checkpoint.deal.shuffle_revision,
                    seed: checkpoint.deal.seed,
                },
                5000,
            )
            .won(82);
            assert!(history_ref.record(seeded_record)?);
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::Easthaven)
                    .wins,
                1
            );
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::KlondikeDrawOne)
                    .wins,
                0
            );
            let wins = history_ref.recent()?;
            let mut replay = crate::history_replay::Selection::default();
            assert!(replay.request(&wins).is_none());
            let (profile, seed) = replay.request(&wins).unwrap();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
            assert!(table.game.is_easthaven());
            assert_eq!(table.game.seed(), 4);
            assert_eq!(table.game.stock_len(), 31);
            assert_ne!(table.save()?.attempt, checkpoint.attempt);
            assert!(!command(&mut table, Action::New, &mut confirm));
            assert!(command(&mut table, Action::New, &mut confirm));
            assert!(table.game.is_easthaven());
            assert_eq!(table.game.seed(), 5);
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }
    #[test]
    fn yukon_catalog_moves_saves_and_replays_without_stock_or_waste() -> io::Result<()> {
        use crate::{
            hit, klondike_held, klondike_top_spots, launch_deal, play_keys, replace_catalog_deal,
            slot, PreparedCheckpoint, Spot, Table,
        };
        use solgame_app::{
            history::{Attempt, Deal},
            resume::{Profile, Store},
        };

        let mut picker = Catalog::new(Variant::DrawOne);
        picker.recent_only = false;
        picker.favorites_only = false;
        picker.query = "yukon".into();
        picker.rebuild();
        for id in ["yukon", "double-yukon", "yukon-cells"] {
            assert!(picker
                .matches
                .iter()
                .any(|&i| VARIANTS[i].spec().id.as_str() == id));
        }
        let original = picker
            .matches
            .iter()
            .copied()
            .find(|&i| VARIANTS[i] == Variant::Yukon)
            .unwrap();
        picker.select(original);
        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(Variant::Yukon));
        picker.preview_input(false, true);
        assert!(picker.start().is_none());
        let chosen = picker.start().unwrap();

        let mut table = Table::new(7);
        let mut free = None;
        let mut spider = None;
        let mut pyramid = None;
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
        assert_eq!(table.game.seed(), 8);
        assert_eq!(table.focus, Spot::Column(0, 0));
        assert!(!table.game.has_stock() && !table.game.has_waste());
        assert!(klondike_top_spots(&table.game).all(|spot| matches!(spot, Spot::Base(_))));
        for spot in [Spot::Stock, Spot::Waste] {
            let r = slot(spot);
            assert_eq!(hit(&table, vec2(r.x + 5., r.y + 5.)), None);
            table.activate(spot);
            assert_eq!(table.focus, Spot::Column(0, 0));
        }
        let mut seen = Vec::new();
        for _ in 0..11 {
            seen.push(table.focus);
            table.change_pile(1);
        }
        assert_eq!(table.focus, Spot::Column(0, 0));
        assert_eq!(
            seen.iter()
                .filter(|spot| matches!(spot, Spot::Base(_)))
                .count(),
            4
        );
        assert!(!play_keys(&mut table, |key| key == KeyCode::D, false).handled());

        assert!(klondike_held(&table, Spot::Column(2, 1), Vec2::ZERO).is_none());
        assert!(klondike_held(&table, Spot::Column(2, 2), Vec2::ZERO).is_some());
        table.activate(Spot::Column(2, 2));
        table.activate(Spot::Column(5, 9));
        assert_eq!(table.game.column(5).len(), 15);
        assert_eq!(table.game.column(2).len(), 2);
        assert!(table.game.column(2)[1].face_up);

        let board = table.game.clone();
        let checkpoint = table.save()?;
        assert_eq!(checkpoint.deal.game.as_str(), "yukon");
        let dir =
            std::env::temp_dir().join(format!("solgame-yukon-route-{:?}", checkpoint.attempt));
        let store = Store::new(dir.join("checkpoint"));
        let history = Ok(History::new(dir.join("history")));
        let result = (|| {
            store.save_generic(&checkpoint)?;
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                Profile::FreeCell,
                901,
            );
            assert!(free.is_some());
            PreparedCheckpoint::load(&store, &history, false)
                .unwrap()
                .install(&mut table, &mut free, &mut spider, &mut pyramid);
            assert!(free.is_none());
            assert_eq!(table.game, board);
            assert_eq!(table.save()?.attempt, checkpoint.attempt);
            assert_eq!(table.history_deal().variant, NativeVariant::Yukon);
            table.undo();
            assert_eq!(
                table.game,
                solgame_app::klondike_game::KlondikeGame::yukon(8)
            );

            let history_ref = history.as_ref().unwrap();
            let seeded_record = Attempt::resume_unwon(
                solgame_app::history::AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
                Deal {
                    variant: NativeVariant::Yukon,
                    shuffle_version: checkpoint.deal.shuffle_revision,
                    seed: checkpoint.deal.seed,
                },
                5000,
            )
            .won(82);
            assert!(history_ref.record(seeded_record)?);
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::Yukon)
                    .wins,
                1
            );
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::KlondikeDrawOne)
                    .wins,
                0
            );
            let wins = history_ref.recent()?;
            let mut replay = crate::history_replay::Selection::default();
            assert!(replay.request(&wins).is_none());
            let (profile, seed) = replay.request(&wins).unwrap();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
            assert_eq!(
                table.game,
                solgame_app::klondike_game::KlondikeGame::yukon(8)
            );
            assert_ne!(table.save()?.attempt, checkpoint.attempt);
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }
    #[test]
    fn russian_catalog_save_and_history_do_not_alias_yukon() -> io::Result<()> {
        use crate::{
            klondike_held, klondike_top_spots, launch_deal, replace_catalog_deal,
            PreparedCheckpoint, Spot, Table,
        };
        use solgame_app::{
            history::{Attempt, Deal},
            resume::{Profile, Store},
        };

        let mut picker = Catalog::new(Variant::Yukon);
        picker.recent_only = false;
        picker.favorites_only = false;
        picker.query = "russian".into();
        picker.rebuild();
        for id in ["russian", "russian-point"] {
            assert!(picker
                .matches
                .iter()
                .any(|&i| VARIANTS[i].spec().id.as_str() == id));
        }
        let original = picker
            .matches
            .iter()
            .copied()
            .find(|&i| VARIANTS[i] == Variant::Russian)
            .unwrap();
        picker.select(original);
        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(Variant::Russian));
        picker.preview_input(false, true);
        assert!(picker.start().is_none());
        let chosen = picker.start().unwrap();

        let mut table = Table::yukon(7);
        let mut free = None;
        let mut spider = None;
        let mut pyramid = None;
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
        assert_eq!(
            table.game,
            solgame_app::klondike_game::KlondikeGame::russian(8)
        );
        assert!(klondike_top_spots(&table.game).all(|spot| matches!(spot, Spot::Base(_))));
        // The opposite-colour Yukon transfer fails, while the same-suit group lands.
        table.activate(Spot::Column(2, 2));
        table.activate(Spot::Column(5, 9));
        assert_eq!(table.game.move_count(), 0);
        table.cancel();
        assert!(klondike_held(&table, Spot::Column(2, 5), Vec2::ZERO).is_some());
        table.activate(Spot::Column(2, 5));
        table.activate(Spot::Column(6, 10));
        assert_eq!(table.game.move_count(), 1);
        assert_eq!(table.game.column(6).len(), 13);

        let board = table.game.clone();
        let checkpoint = table.save()?;
        assert_eq!(checkpoint.deal.game.as_str(), "russian");
        let mut wrong_profile = checkpoint.clone();
        wrong_profile.deal.game = solgame_core::engine::GameId::new("yukon");
        assert!(wrong_profile.replay().is_err());
        let dir =
            std::env::temp_dir().join(format!("solgame-russian-route-{:?}", checkpoint.attempt));
        let store = Store::new(dir.join("checkpoint"));
        let history = Ok(History::new(dir.join("history")));
        let result = (|| {
            store.save_generic(&checkpoint)?;
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                Profile::Yukon,
                8,
            );
            assert_eq!(
                table.game,
                solgame_app::klondike_game::KlondikeGame::yukon(8)
            );
            PreparedCheckpoint::load(&store, &history, false)
                .unwrap()
                .install(&mut table, &mut free, &mut spider, &mut pyramid);
            assert_eq!(table.game, board);
            assert_eq!(table.save()?.attempt, checkpoint.attempt);
            assert_eq!(table.history_deal().variant, NativeVariant::Russian);
            table.undo();
            assert_eq!(
                table.game,
                solgame_app::klondike_game::KlondikeGame::russian(8)
            );

            let history_ref = history.as_ref().unwrap();
            let seeded_record = Attempt::resume_unwon(
                solgame_app::history::AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
                Deal {
                    variant: NativeVariant::Russian,
                    shuffle_version: checkpoint.deal.shuffle_revision,
                    seed: checkpoint.deal.seed,
                },
                5000,
            )
            .won(82);
            assert!(history_ref.record(seeded_record)?);
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::Russian)
                    .wins,
                1
            );
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::Yukon)
                    .wins,
                0
            );
            let wins = history_ref.recent()?;
            let mut replay = crate::history_replay::Selection::default();
            assert!(replay.request(&wins).is_none());
            let (profile, seed) = replay.request(&wins).unwrap();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
            assert_eq!(
                table.game,
                solgame_app::klondike_game::KlondikeGame::russian(8)
            );
            assert_ne!(table.save()?.attempt, checkpoint.attempt);
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }
    #[test]
    fn bakers_catalog_render_save_replay_and_new_preserve_the_freecell_profile() -> io::Result<()> {
        use crate::{
            free_command, free_held, launch_deal, replace_catalog_deal, Action, FreeSpot,
            PreparedCheckpoint, Table, Zone,
        };
        use solgame_app::freecell_game::FreecellGame as Game;
        use solgame_app::{
            history::{Attempt, Deal},
            resume::{Profile, Store},
        };
        use solgame_core::freecell::Profile as RulesProfile;

        let mut picker = Catalog::new(Variant::FreeCell);
        picker.recent_only = false;
        picker.favorites_only = false;
        picker.query = "Bakers Game".into();
        picker.rebuild();
        assert!(picker
            .matches
            .iter()
            .any(|&i| VARIANTS[i].spec().id.as_str()
                == solgame_core::engine::cell_games::KING_ONLY_BAKERS));
        let original = picker
            .matches
            .iter()
            .copied()
            .find(|&i| VARIANTS[i] == Variant::Bakers)
            .unwrap();
        picker.select(original);
        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(Variant::Bakers));
        picker.preview_input(false, true);
        assert!(picker.start().is_none());
        let chosen = picker.start().unwrap();

        let mut table = Table::new(0);
        let mut free = None;
        let mut spider = None;
        let mut pyramid = None;
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
        let active = free.as_mut().unwrap();
        assert_eq!(active.game, Game::with_profile(1, RulesProfile::Bakers));
        let spot = |column, index| FreeSpot(Zone::Column(column), index);
        assert!(free_held(active, spot(1, 5), Vec2::ZERO).is_some());
        // Ordinary FreeCell can move the 8♥ onto 9♣; Baker's refuses it.
        active.activate(spot(0, 6));
        active.activate(spot(2, 6));
        assert_eq!(active.checkpoint()?.actions.len(), 0);
        active.cancel();
        active.activate(spot(1, 5));
        active.activate(spot(4, 5));
        assert_eq!(active.game.columns()[4].len(), 8);

        let board = active.game.clone();
        let checkpoint = active.checkpoint()?;
        assert_eq!(checkpoint.profile, Profile::Bakers);
        let mut wrong_profile = checkpoint.clone();
        wrong_profile.profile = Profile::FreeCell;
        assert!(wrong_profile.replay().is_err());
        let dir =
            std::env::temp_dir().join(format!("solgame-bakers-route-{:?}", checkpoint.attempt));
        let store = Store::new(dir.join("checkpoint"));
        let history = Ok(History::new(dir.join("history")));
        let result = (|| {
            store.save(&checkpoint)?;
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                Profile::FreeCell,
                1,
            );
            assert_eq!(free.as_ref().unwrap().game, Game::new(1));
            PreparedCheckpoint::load(&store, &history, false)
                .unwrap()
                .install(&mut table, &mut free, &mut spider, &mut pyramid);
            let restored = free.as_mut().unwrap();
            assert_eq!(restored.game, board);
            assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
            restored.undo();
            assert_eq!(restored.game, Game::with_profile(1, RulesProfile::Bakers));

            let history_ref = history.as_ref().unwrap();
            let seeded_record = Attempt::resume_unwon(
                checkpoint.attempt,
                Deal {
                    variant: NativeVariant::Bakers,
                    shuffle_version: checkpoint.shuffle_version,
                    seed: checkpoint.seed,
                },
                5000,
            )
            .won(82);
            assert!(history_ref.record(seeded_record)?);
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::Bakers)
                    .wins,
                1
            );
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::FreeCell)
                    .wins,
                0
            );
            let wins = history_ref.recent()?;
            let mut replay = crate::history_replay::Selection::default();
            assert!(replay.request(&wins).is_none());
            let (profile, seed) = replay.request(&wins).unwrap();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
            let active = free.as_mut().unwrap();
            assert_eq!(active.game, Game::with_profile(1, RulesProfile::Bakers));
            assert_ne!(active.checkpoint()?.attempt, checkpoint.attempt);
            let mut confirm = None;
            assert!(!free_command(active, Action::New, &mut confirm));
            assert!(free_command(active, Action::New, &mut confirm));
            assert_eq!(active.game, Game::with_profile(2, RulesProfile::Bakers));
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }
    #[test]
    fn eight_off_routes_all_eight_cells_and_preserves_checkpoint_and_replay() -> io::Result<()> {
        use crate::{
            free_held, free_hit, freecell_cell_rank, launch_deal, replace_catalog_deal, DealMotion,
            FreeSpot, PreparedCheckpoint, Table, Zone,
        };
        use solgame_app::freecell_game::FreecellGame as Game;
        use solgame_app::{
            history::{Attempt, Deal},
            resume::{Profile, Store},
        };
        use solgame_core::freecell::Profile as RulesProfile;

        let mut picker = Catalog::new(Variant::FreeCell);
        picker.recent_only = false;
        picker.favorites_only = false;
        picker.query = "eight off".into();
        picker.rebuild();
        assert_eq!(picker.matches.len(), 1);
        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(Variant::EightOff));
        assert_eq!(
            NativeVariant::from_game_id(solgame_core::engine::freecell::EIGHT_OFF),
            Some(NativeVariant::EightOff)
        );
        picker.preview_input(false, true);
        assert!(picker.start().is_none());
        let chosen = picker.start().unwrap();

        let mut table = Table::new(809);
        let mut free = None;
        let mut spider = None;
        let mut pyramid = None;
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
        let active = free.as_mut().unwrap();
        assert_eq!(active.game, Game::with_profile(810, RulesProfile::EightOff));
        assert_eq!(active.focus, FreeSpot(Zone::Column(0), 5));
        let layout = active.layout();
        let top = layout.top_zones();
        assert_eq!(top.len(), 12);
        for (x, width) in [(0., 1000.), (-250., 1500.)] {
            solgame_app::board::set_visible_span(x, width);
            for (i, &zone) in top.iter().enumerate() {
                let r = layout.slot(zone).unwrap();
                assert!(r.x >= x && r.right() <= x + width);
                assert!(r.bottom() < layout.row);
                assert_eq!(free_hit(active, r.center()), Some(FreeSpot(zone, 0)));
                assert!(top[i + 1..]
                    .iter()
                    .all(|&other| !r.overlaps(&layout.slot(other).unwrap())));
            }
        }
        solgame_app::board::set_visible_span(0., 1000.);
        let focus = active.focus;
        let mut seen = Vec::new();
        for _ in 0..20 {
            seen.push(active.focus.0);
            active.step(1);
        }
        assert_eq!(active.focus, focus);
        assert!(top.iter().all(|zone| seen.contains(zone)));

        let mut motion = DealMotion::default();
        motion.begin(false);
        assert_eq!(DealMotion::rank(&[6; 8], 7, 5), 47);
        for i in 0..8 {
            assert_eq!(
                freecell_cell_rank(&active.game, 48, i),
                (i < 4).then_some(48 + i)
            );
            assert_eq!(
                free_held(active, FreeSpot(Zone::Cell(i), 0), Vec2::ZERO).is_some(),
                i < 4
            );
        }
        assert!(motion.active() && !motion.landed(51, 52));
        let spot = |column, index| FreeSpot(Zone::Column(column), index);
        assert!(free_held(active, spot(4, 4), Vec2::ZERO).is_none());
        active.activate(spot(4, 4));
        assert!(active.selected.is_none());

        // An actual extra cell (slot 8) accepts a normal card and survives round-trip.
        active.activate(spot(0, 5));
        active.activate(FreeSpot(Zone::Cell(7), 0));
        assert!(free_held(active, FreeSpot(Zone::Cell(7), 0), Vec2::ZERO).is_some());
        let board = active.game.clone();
        let checkpoint = active.checkpoint()?;
        assert_eq!(checkpoint.profile, Profile::EightOff);
        assert_eq!(checkpoint.actions.len(), 1);
        let dir =
            std::env::temp_dir().join(format!("solgame-eight-off-route-{:?}", checkpoint.attempt));
        let store = Store::new(dir.join("checkpoint"));
        let history = Ok(History::new(dir.join("history")));
        let result = (|| {
            store.save(&checkpoint)?;
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                Profile::FreeCell,
                810,
            );
            assert_eq!(free.as_ref().unwrap().game, Game::new(810));
            PreparedCheckpoint::load(&store, &history, false)
                .unwrap()
                .install(&mut table, &mut free, &mut spider, &mut pyramid);
            let restored = free.as_mut().unwrap();
            assert_eq!(restored.game, board);
            assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
            restored.undo();
            assert_eq!(
                restored.game,
                Game::with_profile(810, RulesProfile::EightOff)
            );

            let history_ref = history.as_ref().unwrap();
            let seeded_record = Attempt::resume_unwon(
                checkpoint.attempt,
                Deal {
                    variant: NativeVariant::EightOff,
                    shuffle_version: checkpoint.shuffle_version,
                    seed: checkpoint.seed,
                },
                5000,
            )
            .won(82);
            assert!(history_ref.record(seeded_record)?);
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::EightOff)
                    .wins,
                1
            );
            assert_eq!(
                history_ref
                    .summary()?
                    .for_variant(NativeVariant::FreeCell)
                    .wins,
                0
            );
            let wins = history_ref.recent()?;
            let mut replay = crate::history_replay::Selection::default();
            assert!(replay.request(&wins).is_none());
            let (profile, seed) = replay.request(&wins).unwrap();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
            let active = free.as_ref().unwrap();
            assert_eq!(active.game, Game::with_profile(810, RulesProfile::EightOff));
            assert_ne!(active.checkpoint()?.attempt, checkpoint.attempt);
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }

    #[test]
    fn seahaven_routes_ten_columns_and_persists_a_real_win() -> io::Result<()> {
        use crate::{
            free_held, free_hit, freecell_cell_rank, launch_deal, replace_catalog_deal, DealMotion,
            FreeSpot, PreparedCheckpoint, Table, Zone,
        };
        use macroquad::prelude::Vec2;
        use solgame_app::freecell_game::FreecellGame as Game;
        use solgame_app::{
            history::{History, Variant as NativeVariant},
            resume::{Profile, Store},
        };
        use solgame_core::{freecell::Profile as RulesProfile, Suit};

        let mut picker = Catalog::new(Variant::FreeCell);
        picker.recent_only = false;
        picker.query = "seahaven".into();
        picker.rebuild();
        assert_eq!(picker.matches.len(), 1);
        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(Variant::Seahaven));
        picker.preview_input(false, true);
        assert!(picker.start().is_none());
        let chosen = picker.start().unwrap();

        let mut table = Table::new(2);
        let (mut free, mut spider, mut pyramid) = (None, None, None);
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
        let active = free.as_mut().unwrap();
        let initial = Game::with_profile(3, RulesProfile::Seahaven);
        assert_eq!(active.game, initial);
        assert_eq!(active.focus, FreeSpot(Zone::Column(0), 4));
        active.step(-1);
        // From the first column through the top strip to the last column.
        for _ in 0..8 {
            active.step(-1);
        }
        assert_eq!(active.focus, FreeSpot(Zone::Column(9), 4));
        active.step(1);
        assert_eq!(active.focus, FreeSpot(Zone::Cell(0), 0));

        let layout = active.layout();
        let top = layout.top_zones();
        assert_eq!(top.len(), 8);
        for (x, width) in [(0., 1000.), (-250., 1500.)] {
            solgame_app::board::set_visible_span(x, width);
            let mut last_right = x;
            for c in 0..10 {
                let r = layout.slot(Zone::Column(c)).unwrap();
                assert!(r.x >= last_right && r.right() <= x + width);
                assert!(layout.slot(top[0]).unwrap().bottom() < r.y);
                last_right = r.right();
                let card = layout.column(&active.game, c)[4];
                assert_eq!(
                    free_hit(active, card.center()),
                    Some(FreeSpot(Zone::Column(c), 4))
                );
                assert!(free_held(active, FreeSpot(Zone::Column(c), 4), Vec2::ZERO).is_some());
                assert!(free_held(active, FreeSpot(Zone::Column(c), 3), Vec2::ZERO).is_none());
            }
        }
        solgame_app::board::set_visible_span(0., 1000.);
        assert_eq!(DealMotion::rank(&[5; 10], 9, 4), 49);
        for i in 0..4 {
            assert_eq!(
                freecell_cell_rank(&active.game, 50, i),
                (i < 2).then_some(50 + i)
            );
        }

        let timeline: Vec<(usize, usize)> =
            include_str!("../../solgame-core/tests/fixtures/seahaven-seed-3.moves")
                .split_whitespace()
                .map(|pair| {
                    let (from, to) = pair.split_once(':').unwrap();
                    (from.parse().unwrap(), to.parse().unwrap())
                })
                .collect();
        let spot = |g: &Game, n| match n {
            0..=9 => FreeSpot(Zone::Column(n), g.columns()[n].len().saturating_sub(1)),
            10..=13 => FreeSpot(Zone::Cell(n - 10), 0),
            14..=17 => FreeSpot(Zone::Foundation(Suit::ALL[n - 14]), 0),
            _ => panic!("bad fixture pile"),
        };
        let apply = |active: &mut crate::FreeTable, (from, to)| {
            active.transfer(spot(&active.game, from), spot(&active.game, to));
            assert_eq!(active.focus.0, spot(&active.game, to).0);
        };
        for &mv in &timeline[..13] {
            apply(active, mv);
        }
        let board = active.game.clone();
        let checkpoint = active.checkpoint()?;
        assert_eq!(checkpoint.profile, Profile::Seahaven);
        assert_eq!(checkpoint.actions.len(), 13);
        let dir =
            std::env::temp_dir().join(format!("solgame-seahaven-route-{:?}", checkpoint.attempt));
        let store = Store::new(dir.join("checkpoint"));
        let history = Ok(History::new(dir.join("history")));
        let result = (|| {
            store.save(&checkpoint)?;
            let bytes = std::fs::read(dir.join("checkpoint"))?;
            // These exact new codes cannot silently become Eight Off reserve cells.
            assert!(bytes.windows(4).any(|record| record == [1, 20, 1, 1]));
            assert!(bytes.windows(4).any(|record| record == [1, 20, 1, 21]));
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                Profile::EightOff,
                3,
            );
            PreparedCheckpoint::load(&store, &history, false)
                .unwrap()
                .install(&mut table, &mut free, &mut spider, &mut pyramid);
            let active = free.as_mut().unwrap();
            assert_eq!(active.game, board);
            assert_eq!(active.checkpoint()?.attempt, checkpoint.attempt);
            active.undo();
            assert_eq!(active.checkpoint()?.actions.len(), 12);
            for &mv in &timeline[12..] {
                apply(active, mv);
            }
            assert!(active.game.is_won());

            let history_ref = history.as_ref().unwrap();
            let win = active.observe_win().unwrap();
            assert_eq!(win.deal.variant, NativeVariant::Seahaven);
            assert_eq!(win.attempt, checkpoint.attempt);
            assert_eq!(win.moves, timeline.len() as u64);
            assert!(history_ref.record(win)?);
            active.undo();
            assert!(!active.game.is_won());
            apply(active, *timeline.last().unwrap());
            assert!(active.observe_win().is_none());
            let stats = history_ref.summary()?;
            assert_eq!(stats.for_variant(NativeVariant::Seahaven).wins, 1);
            assert_eq!(stats.for_variant(NativeVariant::EightOff).wins, 0);
            let wins = history_ref.recent()?;
            let mut replay = crate::history_replay::Selection::default();
            assert!(replay.request(&wins).is_none());
            let (profile, seed) = replay.request(&wins).unwrap();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
            let active = free.as_ref().unwrap();
            assert_eq!(active.game, initial);
            assert_ne!(active.checkpoint()?.attempt, checkpoint.attempt);
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }

    #[test]
    fn spiderette_catalog_round_trips_partial_stock_and_history_identity() -> io::Result<()> {
        use crate::{
            abandoned_on_replacement, launch_deal, replace_catalog_deal, spider_activate,
            spider_held, spider_hit, DealMotion, PreparedCheckpoint, SpiderSpot, Table, Zone,
        };
        use macroquad::prelude::Vec2;
        use solgame_app::{
            history::{Attempt, History, Variant as NativeVariant},
            resume::{Profile, Store},
            spider_game::SpiderProfile,
        };
        let mut picker = Catalog::new(Variant::SpiderOneSuit);
        picker.recent_only = false;
        picker.query = "spiderette".into();
        picker.rebuild();
        assert_eq!(picker.matches.len(), 1);
        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(Variant::Spiderette));
        picker.preview_input(false, true);
        assert!(picker.start().is_none());
        let chosen = picker.start().unwrap();

        let mut table = Table::new(4);
        let (mut free, mut spider, mut pyramid) = (None, None, None);
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
        let active = spider.as_mut().unwrap();
        assert_eq!(active.game.profile(), SpiderProfile::Spiderette);
        assert_eq!(active.game.seed(), 5);
        assert_eq!(active.game.required_runs(), 4);
        assert_eq!(active.game.stock_rows(), 4);
        let initial = active.game.columns().to_vec();
        let layout = active.layout();
        let stock = SpiderSpot(Zone::Stock, 0);
        active.step(-1);
        assert!(active.focus == SpiderSpot(Zone::Column(6), 6));
        active.step(1);
        assert!(active.focus == stock);
        active.step(1);
        assert!(active.focus == SpiderSpot(Zone::Column(0), 0));
        assert!(layout.slot(Zone::Column(7)).is_none());
        for pos in [(0, 0), (6, 6)] {
            let r = layout.column(&active.game, pos.0)[pos.1];
            let spot = SpiderSpot(Zone::Column(pos.0), pos.1);
            assert!(spider_hit(active, r.center()) == Some(spot));
            assert!(spider_held(active, spot, Vec2::ZERO).is_some());
        }
        assert!(spider_held(active, SpiderSpot(Zone::Column(6), 5), Vec2::ZERO).is_none());
        let mut motion = DealMotion::default();
        for rows_left in (1..=3).rev() {
            spider_activate(active, stock, &mut motion, false);
            assert!(motion.is_spider_stock_row());
            assert_eq!(active.game.stock_rows(), rows_left);
        }
        let checkpoint = active.checkpoint()?;
        assert_eq!(checkpoint.profile, Profile::Spiderette);
        assert_eq!(checkpoint.actions.len(), 3);
        assert_eq!(active.game.stock_len(), 3);
        let before_short_row = active.game.columns().to_vec();
        spider_activate(active, stock, &mut motion, false);
        assert!(!motion.active()); // Even if a previous row's flight was still active.
        assert_eq!(active.game.stock_len(), 0);
        let after_short_row = active.game.columns().to_vec();
        for (i, (before, after)) in before_short_row.iter().zip(&after_short_row).enumerate() {
            assert_eq!(after.len(), before.len() + usize::from(i < 3));
            assert_eq!(&after[..before.len()], before);
        }
        let dir =
            std::env::temp_dir().join(format!("solgame-spiderette-route-{:?}", checkpoint.attempt));
        let store = Store::new(dir.join("checkpoint"));
        let history = Ok(History::new(dir.join("history")));
        let result = (|| {
            store.save(&checkpoint)?;
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                Profile::SpiderFour,
                5,
            );
            assert_eq!(spider.as_ref().unwrap().game.columns().len(), 10);
            PreparedCheckpoint::load(&store, &history, false)
                .unwrap()
                .install(&mut table, &mut free, &mut spider, &mut pyramid);
            let active = spider.as_mut().unwrap();
            assert_eq!(active.game.columns(), &before_short_row);
            assert_eq!(active.checkpoint()?.attempt, checkpoint.attempt);
            spider_activate(active, stock, &mut motion, false);
            assert!(!motion.active());
            assert_eq!(active.game.columns(), &after_short_row);
            active.undo();
            assert_eq!(active.game.columns(), &before_short_row);
            let played = active.attempt_state();
            let progress = abandoned_on_replacement(Some(played), None).unwrap();
            assert_eq!(progress.deal.variant, NativeVariant::Spiderette);
            let history_ref = history.as_ref().unwrap();
            assert!(history_ref.record_abandoned(progress)?);
            let summary = history_ref.summary()?;
            assert_eq!(summary.for_variant(NativeVariant::Spiderette).abandoned, 1);
            assert_eq!(summary.for_variant(NativeVariant::SpiderFour).abandoned, 0);

            // Replay codec with a representative preexisting win record.
            let recorded = Attempt::start(progress.deal).won(70);
            assert!(history_ref.record(recorded)?);
            let wins = history_ref.recent()?;
            let mut replay = crate::history_replay::Selection::default();
            assert!(replay.request(&wins).is_none());
            let (profile, seed) = replay.request(&wins).unwrap();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
            let active = spider.as_ref().unwrap();
            assert_eq!(active.game.profile(), SpiderProfile::Spiderette);
            assert_eq!(active.game.columns(), &initial);
            assert_ne!(active.checkpoint()?.attempt, checkpoint.attempt);
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }
}

#[test]
fn opening_catalog_selects_without_an_abandon_confirmation() {
    let mut picker = Catalog::opening(Variant::FreeCell);
    assert_eq!(picker.start(), Some(Variant::FreeCell));
}

#[test]
fn a_double_click_needs_the_same_tile_soon_after_and_starts_through_the_start_flow() {
    assert!(is_double_click(Some((7, 10.0)), 7, 10.3));
    assert!(!is_double_click(Some((7, 10.0)), 8, 10.3), "another tile");
    assert!(!is_double_click(Some((7, 10.0)), 7, 10.5), "too slow");
    assert!(!is_double_click(None, 7, 10.0), "first click");
    // The shared Start flow: the opening picker starts at once ...
    let mut picker = Catalog::opening(Variant::FreeCell);
    assert!(matches!(
        picker.begin(),
        Some(CatalogAction::Replace(Variant::FreeCell))
    ));
    // ... and an unfinished save asks Continue or New deal instead of replacing it.
    let mut picker = Catalog::opening(Variant::FreeCell);
    let at = picker.selected;
    picker.saved[at] = true;
    assert!(matches!(picker.begin(), Some(CatalogAction::KeepOpen)));
    assert!(picker.choosing);
}
