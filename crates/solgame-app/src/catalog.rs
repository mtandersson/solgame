use crate::appearance::user_config;
use crate::art::{centered, rgb};
use crate::palette::palette;
use macroquad::prelude::*;
use solgame_app::history::History;
use solgame_app::spec_game::SpecGame;
use std::collections::HashSet;
use std::io;

mod favorites_store;
mod filters;
mod gallery;
mod layout;
mod own_rules;
mod play_status;
mod remembered;
mod search_box;
use favorites_store::{read_favorites, save_favorites};
use gallery::*;

pub use layout::Frame;
use layout::Layout as GalleryLayout;

use own_rules::{Editor, Outcome as EditorOutcome};
use play_status::{PlayStatus, STATUS_CHIPS};
use solgame_app::history::Summary;
use solgame_core::{
    engine::registry::{Difficulty, Family},
    scoring::Mode,
};
const MAX_QUERY: usize = 32;
/// Sidebar position after All games, Favorites, Recent and For beginners.
const FIRST_FAMILY: usize = 4;

fn search_byte(character: char) -> Option<u8> {
    (character.is_ascii_alphanumeric() || matches!(character, ' ' | '-' | '?'))
        .then_some(character as u8)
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
    catalog: impl IntoIterator<Item = SpecGame>,
    won: &HashSet<SpecGame>,
) -> Vec<SpecGame> {
    catalog
        .into_iter()
        .filter(|variant| !won.contains(variant))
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
    /// The library in catalog order, each game followed by the player's own rules for it.
    games: Vec<SpecGame>,
    /// Games whose unfinished deal can be continued with the current settings.
    saved: Vec<bool>,
    /// Games with any save slot, even one the current settings do not offer.
    unfinished: Vec<bool>,
    /// The game on the table, once a move has been made in it.
    live: Option<SpecGame>,
    choosing: bool,
    pub resume: bool,
    pub slot_error: bool,
    current: SpecGame,
    pub(crate) opening: bool,
    /// Ask before the chosen game replaces the deal on the table.
    pub(crate) ask_first: bool,
    /// Games are added to a series rather than played.
    picking: bool,
    /// Changed filters are saved for the next visit.
    remembers: bool,
    /// The game highlighted only because the remembered filters hid the current one.
    stand_in: Option<SpecGame>,
    selected: usize,
    armed: bool,
    /// The tile last clicked and when, to recognise a double-click that starts it.
    last_tile: Option<(usize, f64)>,
    preview: Option<SpecGame>,
    editor: Option<Editor>,
    rules_mode: Mode,
    preview_scroll: crate::rules_help::RulesScroll,
    matches: Vec<usize>,
    /// Games in the chosen category that fit the search, whatever their status.
    scope: Vec<usize>,
    first_visible: usize,
    /// When the wheel last moved the list.
    scrolled_at: f64,
    layout: GalleryLayout,
    query: String,
    caret: search_box::Caret,
    favorites: Vec<bool>,
    favorites_only: bool,
    recent: Vec<SpecGame>,
    recent_only: bool,
    beginners_only: bool,
    decks: Option<u8>,
    difficulty: Option<Difficulty>,
    status: Option<PlayStatus>,
    focus: Focus,
    family: Option<Family>,
    families: Vec<Family>,
    rail_index: usize,
    /// The first group on screen when they do not all fit.
    rail_top: usize,
    sort: Sort,
    stats: Option<Result<Summary, ()>>,
    save_failed: bool,
    surprise: Option<Surprise>,
}

/// The game itself, or the original of own rules that were deleted since.
fn still_listed(variant: SpecGame) -> SpecGame {
    match variant {
        game if game.has_own_rules()
            && solgame_app::own_rules::find(game).is_none()
            && !solgame_app::resume::Store::own_rules_slots().contains(&game) =>
        {
            solgame_core::engine::house_rules::parts(game.id())
                .and_then(|(base, _)| SpecGame::from_id(base.id().as_str()))
                .unwrap_or(variant)
        }
        _ => variant,
    }
}

/// The built-in games with the player's own rules after the game they change.
/// `current` and rules with an unfinished deal are included even if they are not
/// (or no longer) saved, so that no deal gets out of reach.
fn catalog_games(
    current: SpecGame,
    saved: Vec<solgame_app::own_rules::Named>,
    unfinished: Vec<solgame_app::spec_game::SpecGame>,
) -> Vec<SpecGame> {
    let mut own: Vec<SpecGame> = saved.into_iter().map(|named| named.game).collect();
    for variant in unfinished.into_iter().chain([current]) {
        if !SpecGame::all().contains(&variant) && !own.contains(&variant) {
            own.push(variant);
        }
    }
    let base = |variant: SpecGame| {
        solgame_core::engine::house_rules::parts(variant.spec().id.as_str())
            .map(|(entry, _)| entry.id())
    };
    let own: Vec<_> = own
        .into_iter()
        .map(|variant| (base(variant), variant))
        .collect();
    let mut games = Vec::with_capacity(SpecGame::all().len() + own.len());
    for &variant in SpecGame::all().iter() {
        games.push(variant);
        let id = &variant.spec().id;
        games.extend(
            own.iter()
                .filter(|(base, _)| *base == Some(id))
                .map(|(_, v)| *v),
        );
    }
    games
}

impl Catalog {
    pub fn opening(default: SpecGame) -> Self {
        let mut picker = Self::new(still_listed(default));
        picker.opening = true;
        picker
    }

    pub fn new(current: SpecGame) -> Self {
        let mut catalog = Self {
            games: Vec::new(),
            saved: Vec::new(),
            unfinished: Vec::new(),
            live: None,
            choosing: false,
            resume: false,
            slot_error: false,
            current,
            opening: false,
            ask_first: crate::appearance::confirm_abandon(),
            picking: false,
            remembers: false,
            stand_in: None,
            selected: 0,
            armed: false,
            preview: None,
            editor: None,
            rules_mode: Mode::Standard,
            preview_scroll: crate::rules_help::RulesScroll::default(),
            matches: Vec::new(),
            scope: Vec::new(),
            first_visible: 0,
            scrolled_at: f64::NEG_INFINITY,
            layout: GalleryLayout::default(),
            query: String::new(),
            caret: search_box::Caret::default(),
            favorites: Vec::new(),
            favorites_only: false,
            recent: crate::recent_games::load(),
            recent_only: false,
            beginners_only: false,
            decks: None,
            difficulty: None,
            status: None,
            focus: Focus::Search,
            family: None,
            families: families(),
            rail_index: 0,
            rail_top: 0,
            sort: Sort::Catalog,
            stats: None,
            save_failed: false,
            surprise: None,
            last_tile: None,
        };
        catalog.list_games(current);
        catalog.follow_selection();
        catalog
    }

    pub fn pick_for_series(&mut self, mode: Mode) {
        self.picking = true;
        self.load_slots(mode);
    }

    /// The games on show with the current search and filters.
    pub fn listed(&self) -> Vec<SpecGame> {
        self.matches
            .iter()
            .map(|&index| self.games[index])
            .collect()
    }

    /// Read the list of games, with the player's own rules, and select one.
    fn list_games(&mut self, selected: SpecGame) {
        self.games = catalog_games(
            self.current,
            solgame_app::own_rules::saved(),
            solgame_app::resume::Store::own_rules_slots(),
        );
        self.selected = self.games.iter().position(|v| *v == selected).unwrap_or(0);
        self.saved = vec![false; self.games.len()];
        self.unfinished = vec![false; self.games.len()];
        self.favorites = user_config("favorites.conf")
            .and_then(|path| read_favorites(&path, &self.games).ok())
            .unwrap_or_else(|| vec![false; self.games.len()]);
        self.matches = (0..self.games.len()).collect();
        self.scope = self.matches.clone();
    }

    fn open_editor(&mut self) {
        if self.matches.contains(&self.selected) {
            self.armed = false;
            self.last_tile = None;
            self.surprise = None;
            self.editor = Editor::open(self.games[self.selected]);
        }
    }

    /// Open the dialog for a new game, whatever game is selected.
    pub fn make_own_game(&mut self) {
        self.editor = Editor::new_game();
    }

    /// Give the open dialog this frame's input, if there is one.
    fn editor_input(&mut self, click: bool, typed: &str) -> bool {
        let Some(editor) = &mut self.editor else {
            return false;
        };
        match editor.input(click, typed) {
            EditorOutcome::Open => (),
            EditorOutcome::Close => self.editor = None,
            EditorOutcome::Show(game) => {
                self.editor = None;
                self.show(game);
            }
        }
        true
    }

    /// List the games again and make `game` visible whatever was filtered.
    fn show(&mut self, game: SpecGame) {
        self.list_games(game);
        self.load_slots(self.rules_mode);
        let selected = self.selected;
        self.rebuild();
        if !self.matches.contains(&selected) {
            self.show_all();
        }
        self.focus = Focus::Gallery;
        self.select(selected);
    }

    /// The games on screen, also those in a row that is partly cut off.
    fn visible(&self) -> impl Iterator<Item = (usize, &usize)> {
        self.matches
            .iter()
            .skip(self.first_visible)
            .take(self.layout.tiles())
            .enumerate()
    }

    fn row_under_pointer(&self, mouse: Vec2) -> Option<(usize, usize)> {
        if !self.layout.control(GALLERY).contains(mouse) {
            return None;
        }
        self.visible().find_map(|(visible, &index)| {
            self.layout
                .row(visible)
                .contains(mouse)
                .then_some((visible, index))
        })
    }

    /// The first game on screen when the list is scrolled to its end. The list
    /// moves by whole rows, so that every game stays in its column.
    fn last_start(&self) -> usize {
        self.matches
            .len()
            .next_multiple_of(self.layout.columns())
            .saturating_sub(self.layout.capacity())
    }

    fn follow_selection(&mut self) {
        let columns = self.layout.columns();
        self.first_visible = self.first_visible.min(self.last_start()) / columns * columns;
        if let Some(selected) = self
            .matches
            .iter()
            .position(|&index| index == self.selected)
        {
            if selected < self.first_visible {
                self.first_visible = selected / columns * columns;
            } else if selected >= self.first_visible + self.layout.capacity() {
                self.first_visible =
                    (selected + 1).next_multiple_of(columns) - self.layout.capacity();
            }
        }
    }

    /// Scroll, but not faster than the eye can follow: a trackpad reports a
    /// small movement in every frame, a mouse wheel one for each notch.
    fn scroll_at(&mut self, now: f64, mouse: Vec2, wheel_y: f32) -> bool {
        const ROW_TIME: f64 = 0.05;
        let scrolled = now - self.scrolled_at >= ROW_TIME && self.scroll(mouse, wheel_y);
        if scrolled {
            self.scrolled_at = now;
        }
        scrolled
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
        let columns = self.layout.columns();
        self.first_visible = if wheel_y < 0. {
            (self.first_visible + columns).min(self.last_start())
        } else {
            self.first_visible.saturating_sub(columns)
        };
        let end = (self.first_visible + self.layout.tiles()).min(self.matches.len());
        let selected = selected.clamp(self.first_visible, end - 1);
        self.highlight(self.matches[selected]);
        true
    }

    fn select(&mut self, index: usize) {
        self.highlight(index);
        self.follow_selection();
    }

    /// Select a game without scrolling, so that a clicked tile stays under the
    /// pointer for a double-click even when it is partly cut off.
    fn highlight(&mut self, index: usize) {
        self.selected = index;
        self.armed = false;
        self.surprise = None;
    }

    fn rebuild(&mut self) {
        let query = gallery::plain(&self.query);
        self.scope = match_indices(
            self.games.iter().enumerate().map(|(i, v)| {
                (
                    i,
                    *v,
                    self.family.is_none_or(|f| f == v.metadata().family)
                        && (!self.favorites_only || self.favorites[i])
                        && (!self.recent_only || self.recent.contains(v))
                        && (!self.beginners_only || self.for_beginners(i))
                        && self.fits(i),
                )
            }),
            &query,
        );
        self.matches = self
            .scope
            .iter()
            .copied()
            .filter(|&i| {
                self.status
                    .is_none_or(|s| self.has_status(i, s) == Some(true))
            })
            .collect();
        match self.sort {
            Sort::Catalog if !self.recent_only => (),
            Sort::Recent | Sort::Catalog => self.matches.sort_by_key(|i| {
                self.recent
                    .iter()
                    .position(|v| *v == self.games[*i])
                    .unwrap_or(usize::MAX)
            }),
            Sort::Name => self.matches.sort_by_key(|i| self.games[*i].title()),
            Sort::Family => self.matches.sort_by_key(|i| {
                (
                    family_name(self.games[*i].metadata().family),
                    self.games[*i].title(),
                )
            }),
            Sort::Played => self.matches.sort_by_key(|i| {
                std::cmp::Reverse(
                    self.stats
                        .as_ref()
                        .and_then(|s| s.as_ref().ok())
                        .map_or(0, |s| s.for_variant(self.games[*i]).played()),
                )
            }),
        }
        // Titles come first, so that Enter opens the game that was typed.
        let closeness = |i: &usize| gallery::closeness(self.games[*i], &query);
        self.matches.sort_by_key(closeness);
        let better = self
            .matches
            .first()
            .is_some_and(|first| closeness(first) < closeness(&self.selected));
        if better || !self.matches.contains(&self.selected) {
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
        self.family = self.families.get(pos.wrapping_sub(FIRST_FAMILY)).copied();
        self.favorites_only = pos == 1;
        self.recent_only = pos == 2;
        self.beginners_only = pos == 3;
        self.follow_rail();
        self.rebuild();
    }

    fn filter_count(&self) -> usize {
        FIRST_FAMILY + self.families.len()
    }

    fn active(&self, i: usize) -> bool {
        match i {
            0 => {
                !self.favorites_only
                    && !self.recent_only
                    && !self.beginners_only
                    && self.family.is_none()
            }
            1 => self.favorites_only,
            2 => self.recent_only,
            3 => self.beginners_only,
            _ => self
                .families
                .get(i - FIRST_FAMILY)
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
        self.follow_rail();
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
            .saturating_sub(self.first_visible)
            .min(self.layout.capacity() - 1);
        self.first_visible = if next {
            (self.first_visible + self.layout.capacity()).min(self.last_start())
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
        let exists = |v, mode| {
            solgame_app::resume::Store::for_game(crate::autosave::id(v, mode))
                .is_ok_and(|s| s.exists() && !s.is_outdated().unwrap_or(false))
        };
        self.unfinished = self
            .games
            .iter()
            .map(|&v| exists(v, Mode::Standard) || exists(v, Mode::Vegas))
            .collect();
        if crate::view_options::current().autosave {
            self.saved = self.games.iter().map(|&v| exists(v, mode)).collect();
        }
    }

    pub fn reader_title(&self) -> &'static str {
        if self.choosing {
            "Enter to continue the saved deal. N replaces it with a new deal. Escape goes back."
        } else if self.armed || self.slot_error {
            self.switch_hint()
        } else if self.preview.is_some() {
            "Rules"
        } else if self.editor.is_some() {
            "Edit rules"
        } else if self.matches.is_empty() {
            "No matching games"
        } else {
            self.games[self.selected].title()
        }
    }

    fn switch_hint(&self) -> &'static str {
        if self.slot_error {
            "Save failed. Deal kept. Esc returns to play."
        } else if crate::view_options::current().autosave
            && self.games[self.selected] != self.current
        {
            "Save current progress and switch games?"
        } else {
            "Replace current deal? Confirm to start."
        }
    }

    fn start(&mut self) -> Option<SpecGame> {
        if self.preview.is_some() || !self.matches.contains(&self.selected) {
            return None;
        }
        if self.opening || self.armed || !self.ask_first {
            Some(self.games[self.selected])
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
                let variant = self.games[self.selected];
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
            .is_none_or(|path| save_favorites(&path, &self.games, &self.favorites).is_err());
    }

    fn arm_surprise(&mut self, wins: io::Result<HashSet<SpecGame>>, next: impl FnMut() -> u32) {
        self.armed = false;
        self.surprise = Some(match wins {
            Err(_) => Surprise::Unreadable,
            Ok(won) => {
                let pool = unwon_games(self.matches.iter().map(|&index| self.games[index]), &won);
                if let Some(selected) = uniform_index(pool.len(), next) {
                    if let Some(index) = self
                        .games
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

    fn resize(&mut self, frame: Frame) {
        if self.layout != frame.layout {
            self.layout = frame.layout;
            self.last_tile = None;
            self.follow_selection();
            self.follow_rail();
        }
    }

    fn load_stats(&mut self, history: &io::Result<History>) {
        if self.stats.is_none() {
            self.stats = Some(
                history
                    .as_ref()
                    .map_err(|_| ())
                    .and_then(|h| h.summary().map_err(|_| ())),
            );
        }
    }

    pub fn input(
        &mut self,
        frame: Frame,
        cursor: Vec2,
        click: bool,
        history: &io::Result<History>,
    ) -> CatalogAction {
        let before = self.shown();
        let action = self.handle_input(frame, cursor, click, history);
        self.keep_shown(before);
        action
    }

    fn handle_input(
        &mut self,
        frame: Frame,
        cursor: Vec2,
        click: bool,
        history: &io::Result<History>,
    ) -> CatalogAction {
        use KeyCode::*;
        self.resize(frame);
        let mouse = frame.pointer(cursor);
        self.load_stats(history);
        if self.editor.is_some() {
            let typed = crate::toolkit::keys::typed();
            self.editor_input(click, &typed);
            return CatalogAction::KeepOpen;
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
                return CatalogAction::Replace(self.games[self.selected]);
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
                rules_frame.wikipedia_input(&mut self.preview_scroll, variant, cursor, click, true);
                self.preview_scroll.input(
                    crate::active_rules(variant, self.rules_mode),
                    crate::ui::help_dialog::score_rule(variant, self.rules_mode),
                    rules_frame.body(),
                );
            }
            return CatalogAction::KeepOpen;
        }

        if self.close_requested(is_key_pressed(Escape) || is_key_pressed(F10), click, mouse) {
            return CatalogAction::Close;
        }
        if is_key_pressed(F6) || (click && self.layout.control(SURPRISE).contains(mouse)) {
            let wins = history
                .as_ref()
                .map_err(|error| io::Error::new(error.kind(), error.to_string()))
                .and_then(History::winning_variants);
            let random = macroquad::rand::RandGenerator::new();
            random.srand(solgame_app::platform::random());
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
        if self.narrowed()
            && (is_key_pressed(F9) || (click && self.show_all_button().contains(mouse)))
        {
            self.show_all();
            return CatalogAction::KeepOpen;
        }
        if (is_key_pressed(F1) || (click && self.layout.control(STAR).contains(mouse)))
            && self.matches.contains(&self.selected)
        {
            self.toggle_favorite(self.selected);
            return CatalogAction::KeepOpen;
        }
        if is_key_pressed(F8) || (click && self.layout.control(OWN_RULES).contains(mouse)) {
            self.open_editor();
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
            let field = self.layout.control(FILTER);
            if field.contains(mouse) {
                self.focus_search(crate::ui_time::seconds());
                self.place_caret(field, mouse.x);
                return CatalogAction::KeepOpen;
            }
            if self.page_rail(mouse) {
                return CatalogAction::KeepOpen;
            }
            if self.layout.control(DECKS).contains(mouse) {
                self.focus = Focus::Decks;
                self.cycle_decks();
                return CatalogAction::KeepOpen;
            }
            if self.layout.control(DIFFICULTY).contains(mouse) {
                self.focus = Focus::Difficulty;
                self.cycle_difficulty();
                return CatalogAction::KeepOpen;
            }
            let entry = self.rail_entries().find(|(_, r)| r.contains(mouse));
            if let Some((pos, _)) = entry {
                self.focus = Focus::Rail;
                self.choose_filter(pos);
                return CatalogAction::KeepOpen;
            }
            if let Some(pos) = (0..STATUS_CHIPS).find(|&i| self.layout.chip(i).contains(mouse)) {
                self.focus = Focus::Status;
                // A second click on the chosen status clears it.
                let again = pos == self.status_position();
                self.choose_status(if again { 0 } else { pos });
                return CatalogAction::KeepOpen;
            }
            if let Some((_, index)) = self.row_under_pointer(mouse) {
                self.focus = Focus::Gallery;
                self.highlight(index);
                // A second click on the same tile runs Start once, like Enter.
                let now = crate::ui_time::seconds();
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
        let wheel = mouse_wheel().1;
        if self.scroll_at(crate::ui_time::seconds(), mouse, wheel) || self.scroll_rail(mouse, wheel)
        {
            return CatalogAction::KeepOpen;
        }
        if is_key_pressed(F3) {
            self.focus_search(crate::ui_time::seconds());
            return CatalogAction::KeepOpen;
        }
        if self.search_input(&typed[..typed_len]) {
            return CatalogAction::KeepOpen;
        }
        if is_key_pressed(Tab) {
            self.focus = self.focus.next(crate::toolkit::keys::shift());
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
                        .min(self.filter_count() - 1);
                    self.choose_filter(pos);
                } else if self.focus == Focus::Status {
                    let pos = self
                        .status_position()
                        .saturating_add_signed(delta.signum())
                        .min(STATUS_CHIPS - 1);
                    self.choose_status(pos);
                } else if matches!(self.focus, Focus::Decks | Focus::Difficulty) {
                    self.step_filter(delta > 0);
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
        if is_key_pressed(Enter) && !matches!(self.focus, Focus::Search | Focus::Gallery) {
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

    fn close_requested(&self, shortcut: bool, click: bool, mouse: Vec2) -> bool {
        shortcut || (click && self.layout.control(BACK).contains(mouse))
    }

    fn dialog_labels(&self) -> (&'static str, &'static str) {
        if self.opening || self.picking {
            ("Game library", "Back")
        } else {
            ("Choose game", "Cancel (Esc)")
        }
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
        if self.saved[self.selected] && !self.picking {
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
            crate::dialog_style::SCRIM,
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
            crate::dialog_style::panel(Rect::new(230., 244., 540., 200.));
            centered(
                self.games[self.selected].title(),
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
            let mouse = frame.pointer(cursor);
            for (r, label, primary) in [
                (CONTINUE_SAVED, "Continue saved deal (Enter)", true),
                (FRESH, "New deal (N)", false),
            ] {
                crate::dialog_style::button(r, label, 17., primary, false, mouse);
            }
        }
        if self.slot_error {
            crate::dialog_style::panel(Rect::new(180., 303., 640., 66.));
            centered(
                "Save or restore failed. Your deal and saved file were kept. Esc to return.",
                500.,
                343.,
                16.,
                rgb(palette().ink),
            );
        }
        if self.editor.is_some() {
            draw_rectangle(
                bounds.x,
                bounds.y,
                bounds.w,
                bounds.h,
                crate::dialog_style::SCRIM,
            );
        }
        pop_camera_state();
        if let Some(editor) = &self.editor {
            editor.draw();
        }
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
    Replace(SpecGame),
}

/// Two clicks on the same tile within this many seconds start it.
const DOUBLE_CLICK: f64 = 0.4;

fn is_double_click(last: Option<(usize, f64)>, index: usize, now: f64) -> bool {
    last.is_some_and(|(tile, at)| tile == index && (0. ..=DOUBLE_CLICK).contains(&(now - at)))
}

#[cfg(test)]
mod tests;
