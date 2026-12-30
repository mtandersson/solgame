//! Platform hosts translate events into these values. No window, renderer
//! context or platform event loop is needed to evaluate them.
use crate::geometry::{Rect, Vec2};
use crate::{
    generic_board::{GenericBoard, Hit},
    generic_table::GenericTable,
};
#[cfg(feature = "window")]
use macroquad::input::KeyCode;

/// The subset of keys that acts directly on the table on both front ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayKey {
    Enter,
    Space,
    Tab,
    Left,
    Right,
    Up,
    Down,
    D,
    Q,
}
use solgame_core::engine::{RuleGame, ZoneId};

const X0: f32 = 14.;
const PITCH: f32 = 65.;
const Y: f32 = 28.;
pub const HEIGHT: f32 = 42.;
const WIDTH: f32 = 63.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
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
    Hint,
    History,
    Change,
    Auto,
    Finish,
    Draw,
    PileHelp,
    SelectDeal,
    CopyDeal,
    Toolbar,
    Status,
    Fullscreen,
    About,
    Exit,
    Sound,
    Volume,
    Autosave,
    Contrast,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    /// Whether each game remembers its own zoom (#899).
    ZoomPerGame,
    /// Whether hidden cards are shown while S is held (#898).
    Reveal,
    /// Menu only: cycles the win animation and shows it (#900).
    WinStyle,
    /// Menu only: freezes the clock, Auto and gestures until resumed.
    Pause,
    /// Menu only: cycles the animation speed.
    Speed,
    Spacing,
    Piles,
    /// Menu only: the rank-by-suit overview of visible cards.
    Overview,
    Practice,
    /// Menu only: every hint for the position at once (#1197).
    AllHints,
    /// Menu only: the current game plays itself (#897).
    Demo,
    /// Menu only: the daily patience calendar.
    Daily,
    /// Menu only: several games in a row (#890).
    Series,
    /// Menu only: the library with the dialog for a new game (#896).
    OwnGame,
    /// Menu only: cycles what Auto does on a new deal.
    AutoStart,
    /// Menu only: the list of played deals, which F5 opens behind the statistics.
    PastDeals,
    /// Menu only: private notes on the patience or the deal.
    Notes,
    /// Keep the position of the deal on the board (#492).
    Mark,
    /// Go back to the marked position and keep where the player was as the new mark.
    ReturnToMark,
    /// Menu and status bar only: the whole position as text (#798).
    CopyState,
    /// Menu only: everything the player keeps, to and from a file (#892).
    Backup,
}

impl Command {
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Whether the command can be carried out here. Only the browser itself can
    /// close its tabs, and a window shown in a terminal has no screen to fill.
    pub fn available(self) -> bool {
        match self {
            Self::Exit => crate::platform::CAN_EXIT,
            Self::Fullscreen => !crate::platform::offscreen_child(),
            _ => true,
        }
    }

    pub const fn rect(self) -> Rect {
        Rect::new(X0 + PITCH * self.index() as f32, Y, WIDTH, HEIGHT)
    }
}

#[cfg(feature = "window")]
impl Command {
    pub const fn command(self) -> (&'static str, KeyCode, bool) {
        match self {
            Self::Games => ("Games", KeyCode::F10, false),
            Self::Save => ("Save", KeyCode::F11, false),
            Self::Resume => ("Continue", KeyCode::F12, false),
            Self::Help => ("Help", KeyCode::F1, false),
            Self::Look => ("Look", KeyCode::A, false),
            Self::New => ("New", KeyCode::N, false),
            Self::Replay => ("Replay", KeyCode::R, false),
            Self::Undo => ("Undo", KeyCode::Z, true),
            Self::Redo => ("Redo", KeyCode::Y, true),
            Self::Hint => ("Hint", KeyCode::H, false),
            Self::History => ("Stats", KeyCode::F5, false),
            Self::PastDeals => ("Past deals", KeyCode::L, false),
            Self::Change => ("Change", KeyCode::F9, false),
            Self::Auto => ("Auto", KeyCode::F7, false),
            Self::Finish => ("Finish", KeyCode::F8, false),
            Self::Draw => ("Draw", KeyCode::F6, false),
            Self::PileHelp => ("Pile help", KeyCode::P, true),
            Self::SelectDeal => ("Select deal…", KeyCode::G, true),
            Self::CopyDeal => ("Copy deal", KeyCode::C, true),
            // Browsers keep Ctrl+T and Ctrl+W for their own tabs.
            Self::Toolbar => ("Toolbar", crate::platform::TAB_KEYS.0, true),
            Self::Status => ("Status bar", KeyCode::B, true),
            Self::Fullscreen => ("Fullscreen", KeyCode::F, true),
            Self::About => ("About Solgame", KeyCode::I, true),
            Self::Sound => ("Sound", KeyCode::M, true),
            Self::Autosave => ("Automatic saving", KeyCode::S, true),
            Self::Volume => ("Volume", KeyCode::L, true),
            Self::ZoomIn => ("Zoom in", KeyCode::Equal, true),
            Self::ZoomOut => ("Zoom out", KeyCode::Minus, true),
            Self::ZoomReset => ("Reset zoom", KeyCode::Key0, true),
            Self::ZoomPerGame => ("Zoom per game", KeyCode::Key0, false),
            Self::Reveal => ("Show hidden cards", KeyCode::S, false),
            Self::WinStyle => ("Win animation", KeyCode::I, false),
            Self::Contrast => ("High contrast", KeyCode::K, true),
            Self::AllHints => ("Super hint", KeyCode::M, false),
            Self::Pause => ("Pause", KeyCode::P, false),
            Self::Speed => ("Animation speed", KeyCode::J, true),
            Self::Spacing => ("Card spacing", KeyCode::R, true),
            Self::Piles => ("Pile overview…", KeyCode::H, true),
            Self::Overview => ("Card overview", KeyCode::O, false),
            Self::Practice => ("Klondike practice", KeyCode::B, false),
            Self::Demo => ("Demo of this game", KeyCode::E, false),
            Self::Daily => ("Daily patience…", KeyCode::E, true),
            Self::Series => ("Series…", KeyCode::Period, true),
            Self::OwnGame => ("Make your own game…", KeyCode::W, false),
            Self::AutoStart => ("Auto on new deals", crate::platform::TAB_KEYS.1, true),
            Self::Notes => ("Notes…", KeyCode::X, true),
            Self::Mark => ("Mark position", KeyCode::D, true),
            Self::ReturnToMark => ("Return to mark", KeyCode::U, true),
            Self::CopyState => ("Copy game state", KeyCode::O, true),
            Self::Backup => ("Back up and restore…", KeyCode::Comma, true),
            Self::Exit => ("Exit", KeyCode::Q, true),
        }
    }
    pub fn label(self) -> &'static str {
        self.command().0
    }
    pub const fn code(self) -> KeyCode {
        self.command().1
    }
    pub fn key(self) -> String {
        let (_, key, ctrl) = self.command();
        match key {
            KeyCode::Equal => "Ctrl++".into(),
            KeyCode::Minus => "Ctrl+-".into(),
            KeyCode::S if !ctrl => "Hold S".into(),
            KeyCode::Key0 if ctrl => "Ctrl+0".into(),
            KeyCode::Key0 => "0".into(),
            KeyCode::Comma => "Ctrl+,".into(),
            KeyCode::Period => "Ctrl+.".into(),
            _ => format!("{}{:?}", if ctrl { "Ctrl+" } else { "" }, key),
        }
    }
}

/// Group commands once. A toolbar command uses the same slot when invoked from here.
pub const MENUS: [(&str, &[Command]); 5] = [
    (
        "Game",
        &[
            Command::New,
            Command::Replay,
            Command::Daily,
            Command::Series,
            Command::OwnGame,
            Command::Notes,
            Command::Pause,
            Command::SelectDeal,
            Command::CopyDeal,
            Command::CopyState,
            Command::Games,
            Command::Change,
            Command::Save,
            Command::Resume,
            Command::Backup,
            #[cfg(not(target_arch = "wasm32"))]
            Command::Exit,
        ],
    ),
    (
        "Edit",
        &[
            Command::Undo,
            Command::Redo,
            Command::Hint,
            Command::AllHints,
            Command::Finish,
            Command::Auto,
            Command::Draw,
            Command::Mark,
            Command::ReturnToMark,
        ],
    ),
    (
        "View",
        &[
            Command::History,
            Command::PastDeals,
            Command::Overview,
            Command::Toolbar,
            Command::Status,
            Command::Fullscreen,
            Command::Contrast,
            Command::ZoomIn,
            Command::ZoomOut,
            Command::ZoomReset,
            Command::ZoomPerGame,
        ],
    ),
    (
        "Options",
        &[
            Command::Look,
            Command::Sound,
            Command::Volume,
            Command::Speed,
            Command::WinStyle,
            Command::Spacing,
            Command::AutoStart,
            Command::Autosave,
            Command::Reveal,
        ],
    ),
    (
        "Help",
        &[
            Command::Help,
            Command::PileHelp,
            Command::Piles,
            Command::Demo,
            Command::Practice,
            Command::About,
        ],
    ),
];

#[derive(Debug, PartialEq, Eq)]
pub enum Navigation {
    Pile(i32),
    Depth(i32),
    Activate,
}

pub fn navigation(pressed: impl Fn(PlayKey) -> bool, shift: bool) -> Option<Navigation> {
    use PlayKey::*;
    if pressed(Enter) || pressed(Space) {
        Some(Navigation::Activate)
    } else if pressed(Tab) || pressed(Left) || pressed(Right) {
        Some(Navigation::Pile(
            if pressed(Left) || pressed(Tab) && shift {
                -1
            } else {
                1
            },
        ))
    } else if pressed(Up) || pressed(Down) {
        Some(Navigation::Depth(if pressed(Up) { -1 } else { 1 }))
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayKeyEffect {
    Unhandled,
    KeepFocusVisibility,
    ShowFocus,
}

impl PlayKeyEffect {
    pub fn handled(self) -> bool {
        self != Self::Unhandled
    }

    /// Return whether keyboard input consumed this frame, independently of
    /// whether a keyboard focus border should appear.
    pub fn apply_focus_visibility(self, keys: &mut bool) -> bool {
        if self == Self::ShowFocus {
            *keys = true;
        }
        self.handled()
    }
}

#[cfg(feature = "window")]
pub fn shared_keys(
    active: &mut GenericTable,
    pressed: impl Fn(KeyCode) -> bool,
    shift: bool,
) -> PlayKeyEffect {
    play_keys(
        active,
        |key| {
            pressed(match key {
                PlayKey::Enter => KeyCode::Enter,
                PlayKey::Space => KeyCode::Space,
                PlayKey::Tab => KeyCode::Tab,
                PlayKey::Left => KeyCode::Left,
                PlayKey::Right => KeyCode::Right,
                PlayKey::Up => KeyCode::Up,
                PlayKey::Down => KeyCode::Down,
                PlayKey::D => KeyCode::D,
                PlayKey::Q => KeyCode::Q,
            })
        },
        shift,
    )
}

pub fn play_keys(
    active: &mut GenericTable,
    pressed: impl Fn(PlayKey) -> bool,
    shift: bool,
) -> PlayKeyEffect {
    let nav = navigation(&pressed, shift);
    if nav.is_none() && !pressed(PlayKey::D) && !pressed(PlayKey::Q) {
        return PlayKeyEffect::Unhandled;
    }
    active.begin_command();
    if active.uses_group_selection() && pressed(PlayKey::Enter) {
        active.confirm_group();
    } else if let Some(nav) = nav {
        match nav {
            Navigation::Pile(d) => active.change_pile(d),
            Navigation::Depth(d) if active.moves_by_rows() => {
                let board = GenericBoard::for_game(&active.game);
                active.change_row(d > 0, |zone| board.slot(zone));
            }
            Navigation::Depth(d) => active.change_depth(d),
            Navigation::Activate => active.activate(active.focus),
        }
    } else if pressed(PlayKey::D) {
        active.draw();
        return PlayKeyEffect::KeepFocusVisibility;
    } else {
        active.quick_move();
    }
    PlayKeyEffect::ShowFocus
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointCommand {
    Save,
    Resume,
}

impl CheckpointCommand {
    pub fn tool(self) -> Command {
        match self {
            Self::Save => Command::Save,
            Self::Resume => Command::Resume,
        }
    }
    pub fn from_tool(tool: Command) -> Option<Self> {
        match tool {
            Command::Save => Some(Self::Save),
            Command::Resume => Some(Self::Resume),
            _ => None,
        }
    }

    pub fn prompt(self) -> &'static str {
        match self {
            Self::Save => "Save this deal and replace any previous save?",
            Self::Resume => "Replace this deal with the saved one?",
        }
    }
}

/// Snapshot for one owner window. The host supplies the active controller's
/// capabilities and current toggle values, never a parallel preference store.
pub struct Commands<'a> {
    pub enabled: &'a [Command],
    pub toggles: &'a [(Command, bool)],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandState {
    pub enabled: bool,
    pub checked: Option<bool>,
}
impl Commands<'_> {
    pub fn state(&self, command: Command) -> CommandState {
        CommandState {
            enabled: self.enabled.contains(&command),
            checked: self
                .toggles
                .iter()
                .find(|(c, _)| *c == command)
                .map(|(_, on)| *on),
        }
    }
    /// Resolve a native menu/accelerator event once. A menu notification
    /// takes precedence even if stale, so its key never falls through.
    #[cfg(feature = "window")]
    pub fn resolve(
        &self,
        menu: Option<Command>,
        shortcut: Option<(KeyCode, bool)>,
    ) -> Option<Command> {
        if let Some(command) = menu {
            return self.state(command).enabled.then_some(command);
        }
        let (key, ctrl) = shortcut?;
        self.enabled
            .iter()
            .copied()
            .find(|c| c.code() == key && c.command().2 == ctrl)
    }
}

/// Commands handled directly by the shared table. Window actions and
/// replacements that require confirmation remain with the session owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableCommand {
    Undo,
    Redo,
    Auto,
}
impl TableCommand {
    pub fn from_command(command: Command) -> Option<Self> {
        match command {
            Command::Undo => Some(Self::Undo),
            Command::Redo => Some(Self::Redo),
            Command::Auto => Some(Self::Auto),
            _ => None,
        }
    }
    pub fn apply(self, table: &mut GenericTable) {
        match self {
            Self::Undo => table.undo(),
            Self::Redo => table.redo(),
            Self::Auto => table.toggle_autoplay(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogRequest {
    pub owner: WindowId,
    pub command: CheckpointCommand,
    serial: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogResult {
    Accept,
    Cancel,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion {
    pub restore_focus: WindowId,
    pub accepted: Option<CheckpointCommand>,
}

/// One modal per owner. The request travels back with the callback so a
/// late response cannot confirm another dialog, even on the same window.
pub struct Dialogs {
    owner: WindowId,
    serial: u64,
    pending: Option<DialogRequest>,
    consume: bool,
}
impl Dialogs {
    pub fn new(owner: WindowId) -> Self {
        Self {
            owner,
            serial: 0,
            pending: None,
            consume: false,
        }
    }
    pub fn request(&mut self, command: CheckpointCommand) -> DialogRequest {
        self.serial += 1;
        let request = DialogRequest {
            owner: self.owner,
            command,
            serial: self.serial,
        };
        self.pending = Some(request);
        request
    }
    /// Repeating the same shortcut accepts the active confirmation.
    /// A different command replaces it with a fresh request.
    pub fn confirm(&mut self, command: CheckpointCommand, confirm_abandon: bool) -> bool {
        if let Some(pending) = self.pending.filter(|d| d.command == command) {
            return self
                .respond(pending, DialogResult::Accept)
                .is_some_and(|r| r.accepted == Some(command));
        }
        if command == CheckpointCommand::Resume && !confirm_abandon {
            if let Some(pending) = self.pending {
                self.respond(pending, DialogResult::Cancel);
            }
            return true;
        }
        self.request(command);
        false
    }
    pub fn pending(&self) -> Option<DialogRequest> {
        self.pending
    }
    pub fn respond(&mut self, request: DialogRequest, result: DialogResult) -> Option<Completion> {
        if self.pending != Some(request) {
            return None;
        }
        self.pending = None;
        self.consume = true;
        Some(Completion {
            restore_focus: request.owner,
            accepted: (result == DialogResult::Accept).then_some(request.command),
        })
    }
    /// Call before dispatching events. A modal response consumes the rest
    /// of this frame, including the pointer event which dismissed it.
    pub fn begin_frame(&mut self, focused: bool, now: f64, delta: f32) -> Frame {
        self.consume = false;
        Frame {
            now,
            delta: if self.board_enabled(focused) {
                delta.max(0.)
            } else {
                0.
            },
        }
    }
    pub fn board_enabled(&self, focused: bool) -> bool {
        focused && !self.consume && self.pending.is_none()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// Monotonic seconds from the host clock.
    pub now: f64,
    /// Animation seconds. Never accumulate time while a modal owns input.
    pub delta: f32,
}

/// Uniform board transform. Device coordinates use the host's framebuffer
/// units, which may differ from client points on HiDPI screens.
#[derive(Clone, Copy, Debug)]
pub struct Projection {
    pub scale: f32,
    pub origin: Vec2,
    pub extent: Vec2,
}
impl Projection {
    pub fn fit(device: Vec2, board: Vec2, top: f32, zoom: f32, pan: Vec2) -> Self {
        Self::fit_within(device, board, top, f32::INFINITY, zoom, pan)
    }

    /// Like `fit`, but a board unit never takes more than `limit` device units
    /// before `zoom`; a larger window then shows more table around the board.
    pub fn fit_within(
        device: Vec2,
        board: Vec2,
        top: f32,
        limit: f32,
        zoom: f32,
        pan: Vec2,
    ) -> Self {
        let scale = (device.x / board.x)
            .min(device.y / board.y)
            .min(limit)
            .max(0.01);
        let extent = device / scale;
        let origin = Vec2::new(-(extent.x - board.x) / 2., top);
        let zoom = zoom.max(1.);
        let extent = extent / zoom;
        Self {
            scale: scale * zoom,
            extent,
            origin: origin + pan.clamp(Vec2::ZERO, Vec2::splat(zoom - 1.)) * extent,
        }
    }
    pub fn logical(self, device: Vec2) -> Vec2 {
        device / self.scale + self.origin
    }
    pub fn device(self, logical: Vec2) -> Vec2 {
        (logical - self.origin) * self.scale
    }
    pub fn bounds(self) -> Rect {
        Rect::new(self.origin.x, self.origin.y, self.extent.x, self.extent.y)
    }
}

/// Piles in paint order. The host paints backs for face-down states.
/// Geometry and pointer hits share one immutable position and layout.
pub struct BoardView<'a> {
    pub game: &'a RuleGame,
    pub board: &'a GenericBoard,
}
pub struct Pile {
    pub zone: ZoneId,
    pub slot: Rect,
    pub rects: Vec<Rect>,
    pub fanned: bool,
    /// How far each card is turned around its own centre, in radians.
    pub angle: f32,
}
impl BoardView<'_> {
    pub fn hit(&self, logical: Vec2) -> Option<Hit> {
        self.board.hit(self.game, logical)
    }
    pub fn piles(&self) -> impl Iterator<Item = Pile> + '_ {
        self.board
            .draw_order(self.game)
            .into_iter()
            .filter_map(|zone| {
                Some(Pile {
                    zone,
                    slot: self.board.slot(zone)?,
                    rects: self.board.card_rects(self.game, zone),
                    fanned: self.board.fanned(self.game, zone),
                    angle: self.board.angle(zone),
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::BoardLayout;
    use crate::geometry::vec2;
    #[cfg(feature = "window")]
    use solgame_core::engine::Game as _;
    use solgame_core::engine::ZoneRole;

    #[test]
    fn a_key_that_leaves_focus_on_stock_retires_the_draw() {
        for key in [PlayKey::Up, PlayKey::Q] {
            let mut table = GenericTable::new("klondike-draw1", 42).unwrap();
            play_keys(&mut table, |k| k == PlayKey::D, false);
            let draw = table.announcement();
            assert!(draw.starts_with("Drew "));
            play_keys(&mut table, |_| false, false);
            assert_eq!(table.announcement(), draw);
            play_keys(&mut table, |k| k == key, false);
            assert_eq!(table.announcement(), "Stock, 23 cards");
            assert!(table.message.is_empty());
        }
    }

    #[test]
    #[cfg(feature = "window")]
    fn one_dispatch_for_menu_and_shortcut_with_the_same_save_timeline() {
        let mut table = GenericTable::new("klondike-draw1", 5).unwrap();
        let commands = Commands {
            enabled: &[Command::Auto, Command::Undo],
            toggles: &[(Command::Auto, false)],
        };
        assert_eq!(
            commands.state(Command::Auto),
            CommandState {
                enabled: true,
                checked: Some(false)
            }
        );
        assert_eq!(commands.state(Command::Undo).checked, None);
        let undo = Some((KeyCode::Z, true));
        assert_eq!(commands.resolve(Some(Command::Redo), undo), None);
        assert_eq!(commands.resolve(None, Some((KeyCode::Z, false))), None);
        for _ in 0..2 {
            assert_eq!(
                shared_keys(&mut table, |k| k == KeyCode::D, false),
                PlayKeyEffect::KeepFocusVisibility
            );
        }
        assert_eq!(table.game.move_count(), 2);
        let event = commands.resolve(Some(Command::Undo), undo).unwrap();
        TableCommand::from_command(event).unwrap().apply(&mut table);
        let saved = table.save().unwrap();
        assert_eq!(saved.actions.len(), 1);
        let replay = saved.replay().unwrap();
        assert_eq!(replay.deal_id(), table.game.deal_id());
        assert_eq!(replay.move_count(), 1);
        assert_eq!(commands.resolve(None, undo), Some(Command::Undo));
        TableCommand::from_command(commands.resolve(None, Some((KeyCode::F7, false))).unwrap())
            .unwrap()
            .apply(&mut table);
        assert!(table.autoplay_enabled());
    }

    #[test]
    fn cancel_consumes_the_frame_and_rejects_late_or_foreign_results() {
        let owner = WindowId(7);
        let mut dialogs = Dialogs::new(owner);
        let mut other = Dialogs::new(WindowId(8));
        let request = dialogs.request(CheckpointCommand::Save);
        let foreign = other.request(CheckpointCommand::Save);
        assert_eq!(dialogs.begin_frame(true, 12., 0.02).delta, 0.);
        assert_eq!(dialogs.respond(foreign, DialogResult::Accept), None);
        assert_eq!(
            dialogs.respond(request, DialogResult::Cancel),
            Some(Completion {
                restore_focus: owner,
                accepted: None
            })
        );
        assert!(!dialogs.board_enabled(true));
        assert_eq!(dialogs.begin_frame(false, 13., 1.).delta, 0.);
        assert!(!dialogs.board_enabled(false));
        let frame = dialogs.begin_frame(true, 14., 0.01);
        assert!(dialogs.board_enabled(true));
        assert_eq!((frame.now, frame.delta), (14., 0.01));
        assert!(!dialogs.confirm(CheckpointCommand::Save, true));
        assert_eq!(dialogs.respond(request, DialogResult::Accept), None);
        assert!(dialogs.confirm(CheckpointCommand::Save, true));
        assert!(!dialogs.board_enabled(true));
        assert!(dialogs.pending().is_none());
    }

    #[test]
    fn device_pointer_hits_the_drawn_card_across_scales() {
        let table = GenericTable::new("klondike-draw1", 5).unwrap();
        let game = &table.game;
        let board = GenericBoard::new(game, BoardLayout::KLONDIKE);
        let view = BoardView {
            board: &board,
            game,
        };
        let zone = game.spec().zones_of(ZoneRole::Tableau)[2];
        let pile = view.piles().find(|p| p.zone == zone).unwrap();
        let point = pile.rects.last().unwrap().center();
        let size = vec2(1000., 685.);
        for scale in [1., 1.5, 2.] {
            let fit = Projection::fit(size * scale, size, 0., 1., Vec2::ZERO);
            assert!(fit.device(point).distance(point * scale) < 0.001);
            let zoom = Projection::fit(size * scale, size, 0., 1.5, vec2(0.1, 0.2));
            let logical = zoom.logical(zoom.device(point));
            assert_eq!(view.hit(logical), Some(Hit { zone, index: 2 }));
        }
    }
}
