//! The filters and the order of the library, kept from one visit to the next.
use super::filters::{deck_counts, DIFFICULTIES};
use super::{Catalog, Family, PlayStatus, Sort, FIRST_FAMILY};
use crate::appearance::{atomic_save, user_config};
use solgame_app::history::History;
use solgame_core::engine::registry::Difficulty;
use std::{fmt::Debug, io};

const FILE: &str = "library.conf";

/// What the library shows and in which order. The search is not part of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Shown {
    pub favorites: bool,
    pub recent: bool,
    pub beginners: bool,
    pub family: Option<Family>,
    pub status: Option<PlayStatus>,
    pub decks: Option<u8>,
    pub difficulty: Option<Difficulty>,
    pub sort: Sort,
}

/// The option with this name in the file. Unknown names count as no choice.
fn named<T: Copy + Debug>(options: &[T], name: Option<&str>) -> Option<T> {
    let name = name?;
    options.iter().copied().find(|o| format!("{o:?}") == name)
}

impl Shown {
    pub(super) fn parse(text: &str, families: &[Family]) -> Self {
        let value = |key: &str| {
            text.lines()
                .filter_map(|line| line.split_once('='))
                .find(|(name, _)| *name == key)
                .map(|(_, value)| value.trim())
        };
        let on = |key| value(key) == Some("true");
        Self {
            favorites: on("favorites"),
            recent: on("recent"),
            beginners: on("beginners"),
            family: named(families, value("group")),
            status: named(&PlayStatus::ALL, value("status")),
            decks: named(&deck_counts(), value("decks")),
            difficulty: named(&DIFFICULTIES, value("difficulty")),
            sort: named(&Sort::ALL, value("sort")).unwrap_or_default(),
        }
    }

    pub(super) fn encode(self) -> String {
        fn name<T: Debug>(choice: Option<T>) -> String {
            choice.map_or_else(|| "any".into(), |c| format!("{c:?}"))
        }
        format!(
            "favorites={}\nrecent={}\nbeginners={}\ngroup={}\nstatus={}\ndecks={}\ndifficulty={}\nsort={:?}\n",
            self.favorites,
            self.recent,
            self.beginners,
            name(self.family),
            name(self.status),
            name(self.decks),
            name(self.difficulty),
            self.sort
        )
    }

    fn save(self) -> io::Result<()> {
        let path = user_config(FILE).ok_or_else(|| io::Error::other("no config directory"))?;
        if let Some(folder) = path.parent() {
            solgame_app::files::create_dir_all(folder)?;
        }
        atomic_save(&path, self.encode().as_bytes())
    }
}

impl Catalog {
    /// Show the library as it was left, and keep later changes for the next time.
    /// Call it last: the filters need the saved deals and the history.
    pub fn recall(&mut self, history: &io::Result<History>) {
        self.load_stats(history);
        self.remembers = true;
        let text = user_config(FILE).and_then(|path| solgame_app::files::read_to_string(path).ok());
        if let Some(text) = text {
            self.start_with(Shown::parse(&text, &self.families));
        }
    }

    pub(super) fn start_with(&mut self, shown: Shown) {
        let before = self.selected;
        self.set_shown(shown);
        self.stand_in = (self.selected != before).then(|| self.games[self.selected]);
    }

    pub(super) fn shown(&self) -> Shown {
        Shown {
            favorites: self.favorites_only,
            recent: self.recent_only,
            beginners: self.beginners_only,
            family: self.family,
            status: self.status,
            decks: self.decks,
            difficulty: self.difficulty,
            sort: self.sort,
        }
    }

    pub(super) fn set_shown(&mut self, shown: Shown) {
        self.favorites_only = shown.favorites;
        self.recent_only = shown.recent;
        self.beginners_only = shown.beginners;
        self.family = shown.family;
        self.status = shown.status;
        self.decks = shown.decks;
        self.difficulty = shown.difficulty;
        self.sort = shown.sort;
        self.rail_index = self
            .families
            .iter()
            .position(|f| Some(*f) == shown.family)
            .map(|at| FIRST_FAMILY + at)
            .or_else(|| (1..FIRST_FAMILY).find(|&entry| self.active(entry)))
            .unwrap_or(0);
        self.follow_rail();
        self.rebuild();
    }

    /// Whether a filter or the search may be hiding games.
    pub(super) fn narrowed(&self) -> bool {
        let everything = Shown {
            sort: self.sort,
            ..Shown::default()
        };
        !self.query.is_empty() || self.shown() != everything
    }

    /// Clear every filter and the search, but keep the order and the selected game.
    /// Without a game the player selected, go back to the current one.
    pub(super) fn show_all(&mut self) {
        let unchosen = self.matches.is_empty() || self.stand_in == Some(self.games[self.selected]);
        if let Some(current) = self
            .games
            .iter()
            .position(|&game| unchosen && game == self.current)
        {
            self.selected = current;
        }
        self.stand_in = None;
        self.query.clear();
        self.caret = Default::default();
        self.set_shown(Shown {
            sort: self.sort,
            ..Shown::default()
        });
    }

    pub(super) fn keep_shown(&self, before: Shown) {
        if self.remembers && self.shown() != before {
            if let Err(e) = self.shown().save() {
                eprintln!("Could not save the library filters: {e}");
            }
        }
    }
}
