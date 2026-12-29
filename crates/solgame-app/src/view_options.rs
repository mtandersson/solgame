//! Window settings are independent of the appearance preview and its Cancel action.
use crate::appearance::{save_config, user_config};
#[cfg(feature = "window")]
use crate::chrome::Tool;
/// The player's choice of animation (#900).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Falling,
    Fountain,
    Wheel,
    Wave,
    /// Another one of these every time.
    Random,
}

impl Style {
    pub const ALL: [Self; 5] = [
        Self::Falling,
        Self::Fountain,
        Self::Wheel,
        Self::Wave,
        Self::Random,
    ];

    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Falling => "Win animation: Falling",
            Self::Fountain => "Win animation: Fountain",
            Self::Wheel => "Win animation: Wheel",
            Self::Wave => "Win animation: Wave",
            Self::Random => "Win animation: Random",
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Falling => "falling",
            Self::Fountain => "fountain",
            Self::Wheel => "wheel",
            Self::Wave => "wave",
            Self::Random => "random",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.key() == key)
    }
}

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub autosave: bool,
    /// The zoom of the game on the table.
    pub zoom: u16,
    /// Each game remembers its own zoom (#899).
    pub zoom_per_game: bool,
    pub contrast: bool,
    /// Hidden cards may be shown, which marks the deal as helped (#898).
    pub reveal: bool,
    /// What the cards do after a win (#900).
    pub win: Style,
    pub toolbar: bool,
    pub status: bool,
    pub fullscreen: bool,
}
impl Default for View {
    fn default() -> Self {
        Self {
            autosave: true,
            zoom: 100,
            zoom_per_game: false,
            contrast: false,
            reveal: false,
            win: Style::Falling,
            toolbar: true,
            status: true,
            fullscreen: false,
        }
    }
}
/// The zoom levels behind `View::zoom`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Zooms {
    /// For all games, and for a game that has none of its own.
    shared: u16,
    games: BTreeMap<String, u16>,
    /// The game on the table.
    game: String,
}

impl Zooms {
    const fn new() -> Self {
        Self {
            shared: 100,
            games: BTreeMap::new(),
            game: String::new(),
        }
    }

    /// A line this version cannot read is skipped.
    fn parse(text: &str) -> Self {
        let level = |text: &str| {
            let level = text.parse().ok()?;
            matches!(level, 100 | 125 | 150 | 175 | 200).then_some(level)
        };
        let games = text.lines().filter_map(|line| {
            let (game, zoom) = line.strip_prefix("game-zoom=")?.split_once(':')?;
            Some((game.to_owned(), level(zoom)?))
        });
        Self {
            shared: text
                .lines()
                .find_map(|line| level(line.strip_prefix("zoom=")?))
                .unwrap_or(100),
            games: games.collect(),
            game: String::new(),
        }
    }

    fn encode(&self) -> String {
        let games = self.games.iter();
        let games = games.map(|(game, zoom)| format!("game-zoom={game}:{zoom}\n"));
        format!("zoom={}\n{}", self.shared, games.collect::<String>())
    }

    /// A game with rules of the player's own starts with the zoom of the game
    /// that it was made from.
    fn level(&self, per_game: bool) -> u16 {
        let base = self.game.split("--").next().unwrap_or_default();
        let own = self.games.get(&self.game).or_else(|| self.games.get(base));
        own.filter(|_| per_game).copied().unwrap_or(self.shared)
    }

    fn set(&mut self, per_game: bool, zoom: u16) {
        if per_game && !self.game.is_empty() {
            self.games.insert(self.game.clone(), zoom);
        } else {
            self.shared = zoom;
        }
    }
}

thread_local! {
    static CURRENT: Cell<View> = Cell::new(View::default());
    static ZOOMS: RefCell<Zooms> = const { RefCell::new(Zooms::new()) };
}
pub fn current() -> View {
    CURRENT.with(Cell::get)
}

impl View {
    fn parse(text: &str) -> Self {
        let has = |value| text.lines().any(|line| line == value);
        Self {
            autosave: !has("autosave=false"),
            zoom: 100,
            zoom_per_game: has("zoom-per-game=true"),
            contrast: has("contrast=true"),
            reveal: has("reveal=true"),
            win: text
                .lines()
                .find_map(|line| Style::from_key(line.strip_prefix("win=")?))
                .unwrap_or_default(),
            toolbar: !has("toolbar=false"),
            status: !has("status=false"),
            fullscreen: has("fullscreen=true"),
        }
    }
    fn encode(self) -> String {
        format!(
            "toolbar={}\nstatus={}\nfullscreen={}\ncontrast={}\nreveal={}\nwin={}\nzoom-per-game={}\nautosave={}\n",
            self.toolbar,
            self.status,
            self.fullscreen,
            self.contrast,
            self.reveal,
            self.win.key(),
            self.zoom_per_game,
            self.autosave
        )
    }
    fn save(self) -> std::io::Result<()> {
        if cfg!(test) {
            // Not over the settings of whoever runs the tests.
            return Ok(());
        }
        let text = self.encode() + &ZOOMS.with_borrow(Zooms::encode);
        save_config("view.conf", &text)
    }
}
#[cfg(feature = "window")]
pub fn load() {
    load_quietly();
    if current().fullscreen && Tool::Fullscreen.available() {
        macroquad::window::set_fullscreen(true);
    }
}

/// Read the settings without a window to apply them to.
pub fn load_quietly() {
    let text = user_config("view.conf")
        .and_then(|p| solgame_app::files::read_to_string(p).ok())
        .unwrap_or_default();
    let mut view = View::parse(&text);
    let zooms = Zooms::parse(&text);
    view.zoom = zooms.level(view.zoom_per_game);
    ZOOMS.set(zooms);
    CURRENT.with(|c| c.set(view));
}
/// Turn high contrast on, for preferences saved with the old 'Contrast' window style.
pub fn enable_contrast() {
    let mut view = current();
    view.contrast = true;
    CURRENT.with(|c| c.set(view));
    if let Err(e) = view.save() {
        eprintln!("Could not save window settings: {e}");
    }
}
/// Follow the browser when it leaves fullscreen by itself.
#[cfg(target_arch = "wasm32")]
pub fn sync_fullscreen() {
    let mut view = current();
    view.fullscreen = solgame_app::platform::fullscreen();
    CURRENT.with(|c| c.set(view));
}
/// Use the zoom of `game`, which is on the table now.
pub fn follow(game: &str) {
    ZOOMS.with_borrow_mut(|zooms| {
        if zooms.game != game {
            zooms.game = game.to_owned();
            let mut view = current();
            view.zoom = zooms.level(view.zoom_per_game);
            CURRENT.set(view);
        }
    });
}
#[cfg(feature = "window")]
pub fn toggle(tool: Tool) {
    let mut view = current();
    match tool {
        Tool::Autosave => view.autosave = !view.autosave,
        Tool::WinStyle => view.win = view.win.next(),
        Tool::Reveal => view.reveal = !view.reveal,
        Tool::Contrast => view.contrast = !view.contrast,
        Tool::ZoomIn => view.zoom = (view.zoom + 25).min(200),
        Tool::ZoomOut => view.zoom = view.zoom.saturating_sub(25).max(100),
        Tool::ZoomReset => view.zoom = 100,
        Tool::ZoomPerGame => view.zoom_per_game = !view.zoom_per_game,
        Tool::Toolbar => view.toolbar = !view.toolbar,
        Tool::Status => view.status = !view.status,
        Tool::Fullscreen if tool.available() => {
            view.fullscreen = !view.fullscreen;
            macroquad::window::set_fullscreen(view.fullscreen);
        }
        _ => return,
    }
    ZOOMS.with_borrow_mut(|zooms| match tool {
        Tool::ZoomIn | Tool::ZoomOut | Tool::ZoomReset => zooms.set(view.zoom_per_game, view.zoom),
        Tool::ZoomPerGame => view.zoom = zooms.level(view.zoom_per_game),
        _ => {}
    });
    CURRENT.with(|c| c.set(view));
    if let Err(e) = view.save() {
        eprintln!("Could not save window settings: {e}");
    }
}

#[test]
fn view_options_round_trip() {
    assert_eq!(View::parse(""), View::default());
    for bits in 0..8 {
        let v = View {
            autosave: bits & 1 != 0,
            contrast: bits & 1 != 0,
            reveal: bits & 4 != 0,
            win: Style::ALL[bits as usize % 5],
            zoom: 100,
            zoom_per_game: bits & 2 != 0,
            toolbar: bits & 1 != 0,
            status: bits & 2 != 0,
            fullscreen: bits & 4 != 0,
        };
        assert_eq!(View::parse(&v.encode()), v);
    }
}

#[test]
#[cfg(feature = "window")]
fn each_game_keeps_its_own_zoom_when_that_is_on() {
    let zoom_in = |times| (0..times).for_each(|_| toggle(Tool::ZoomIn));
    // Settings from before: one zoom for all games.
    let old = "toolbar=true\nzoom=125\n";
    assert!(!View::parse(old).zoom_per_game);
    ZOOMS.set(Zooms::parse(old));
    follow("klondike-draw1");
    assert_eq!(current().zoom, 125);
    zoom_in(1);
    follow("spider");
    assert_eq!(current().zoom, 150);

    // Every game starts from the zoom that was in use.
    toggle(Tool::ZoomPerGame);
    assert_eq!(current().zoom, 150);
    zoom_in(1);
    follow("freecell");
    assert_eq!(current().zoom, 150);
    toggle(Tool::ZoomReset);
    follow("spider--d2");
    assert_eq!(current().zoom, 175);
    toggle(Tool::ZoomOut);
    toggle(Tool::ZoomOut);
    follow("spider");
    assert_eq!(current().zoom, 175);
    let stored = ZOOMS.with_borrow(Zooms::encode);
    let read = Zooms::parse(&(stored + "game-zoom=golf:90\ngame-zoom=yukon\n"));
    assert_eq!(read.shared, 150);
    let games = [("freecell", 100), ("spider", 175), ("spider--d2", 125)];
    assert_eq!(
        read.games,
        games.map(|(game, zoom)| (game.into(), zoom)).into()
    );

    // Back to one zoom, and the games' own are still there later.
    toggle(Tool::ZoomPerGame);
    assert_eq!(current().zoom, 150);
    toggle(Tool::ZoomPerGame);
    assert_eq!(current().zoom, 175);
}
