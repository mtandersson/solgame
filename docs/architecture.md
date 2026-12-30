# Solgame architecture

See [Adding a patience](adding-a-patience.md) for a walkthrough of a new game.

A game is data: a file that describes the table, the deal and the rules. One
engine plays all of them and one table draws all of them, so a new game normally
needs no new code in the app.

## The two crates

| Crate | Holds | Never does |
| --- | --- | --- |
| `solgame-core` | Cards, shuffling, rules, the games, scoring, the save format, hints and Auto's safe moves | Reads the clock, the disk or the screen |
| `solgame-app` | Window, input, drawing, animation, sound, dialogs, files, history and statistics | Decides whether a move is legal |

`solgame-app` builds one program, `solgame`, for the desktop, terminal and browser.

## A game is data

Each game has one file, `crates/solgame-core/src/games/<family>/<game>.rs`. It
holds three things:

- its `BuiltinIdentity`: the stable ID and the title;
- a factory that returns a `GameSpec`: zones, deal, move rules, stock policy and
  win rule, written from `GameSpec::named(IDENTITY)` or from a similar game;
- its `DEFINITION`: catalog text, family, difficulty, navigation and the
  `DesktopProfile` that names its layout.

`use crate::games::prelude::*;` is the only import most games need. Parts that
several games share are in the family folder, often in `builders.rs`.

`engine/registry.rs` lists every `DEFINITION`. The catalog, search, favourites,
help, history and statistics are all derived from that list. In the app,
`SpecGame` is the one type for a game, and wraps its registry entry.

The rule vocabulary is in `engine/spec.rs`. It is a closed set of typed choices,
not a language. A rule that no combination can express gets a new choice there,
together with its behaviour in `engine/rules`, its sentence in
`engine/rule_text.rs`, and its place in `engine/dead_end/reach.rs`.

## The engine

`RuleGame` interprets a `GameSpec`. Everything uses it through the `Game` trait in
`engine/model.rs`:

- `Action` is one enum for all games. It names zones, never game-specific piles.
- `legal_actions`, `check` and `can_apply` answer what is allowed.
- `apply` changes the board and returns `Events` (cards moved, turned over and so
  on). Animation and sound follow the events. They never decide a rule.
- `view` lists the zones with their cards. `outcome` tells if the deal is
  won, still in play or stuck.
- `undo` and `redo` step through the timeline.

Other modules work on any spec:

- `assist` finds foundation moves, safe ones, and a plan that finishes the deal.
- `house_rules` builds the player's own variants of a game.
- `dead_end` tells whether a deal can still be won, judged only by the cards the
  player has seen. `dead_end/reach.rs` restates the rules as an easier game, so a
  new kind of rule must be allowed for there. Its tests cover the whole catalog.

## Stable deals and saves

`DealId` is the game's ID, its rules revision, the shuffle revision and the seed.
It always means the same deal. A change that alters the rules or the shuffle of a
released game must raise the matching revision.

`engine/save.rs` stores a `SaveGame`: the `DealId` and the ordered actions, with a
version and a checksum. Loading replays the actions. It refuses an unknown game or
another revision instead of guessing. Keep the file format version separate
from both deal revisions.

When changing persistence, replace saves atomically and preserve an unreadable
save so the player can recover it. The regression test
`saves_round_trip_and_unreadable_files_are_preserved` covers this case.
Resuming continues the existing attempt. Replaying a deal starts a fresh
attempt and must leave the original result intact.

## Platform and interface selection

Cargo selects the available interfaces. A native build can contain the window,
the terminal, or both. `launch.rs` chooses at startup: the window in a graphical
environment, otherwise the terminal, unless `--tui` or `--server` says so.
The browser requires the window feature.

Keep target-specific dependencies and imports at module boundaries. Library
services must be usable without importing the window executable. The window
selects its clipboard and creates a fresh file picker for each dialog. Share
persistent storage across callers and keep the game clock with the table.

In the library, `platform.rs` selects storage, audio and UI capabilities.
In the window binary, `services.rs` selects the clipboard and picker.
The two implementations in `session/` keep browser close warnings and
recovery out of the frame loop. Only window builds include `Appearance.visual`.
The disabled screen reader never evaluates its view callback.

Check changes to these boundaries with the default build, the combined
`--features tui` build, `scripts/check-terminal.sh`, a window-only build without
default features, and `scripts/build-web.sh`. Also run
`node scripts/test-web-buffers.mjs` when changing the browser bridge.

## The app

[Frontend](../crates/solgame-app/src/frontend.rs) shares command handling,
Auto and win recording between the graphical board (`BoardFrame`) and the
terminal (`tui::App`). Each interface runs its own event loop, translates
input and decides how to present a win.

The table's [Clock](../crates/solgame-app/src/clock.rs) drives Auto and Finish.
The start screen and game loop each sample it once per frame. Nested UI code
uses `ui_time::seconds()` and `ui_time::delta()` for effects and input timing.
Tests advance `ManualClock` explicitly. Searches that need to yield within a
frame measure their work with a live monotonic `platform::Instant` instead.

- `generic_table::GenericTable` holds the deal being played: focus, selection,
  undo, Auto and saving. Mouse and keyboard end in the same calls.
  Animations show an accepted move. Skipping one must leave the same board.
- `generic_board::GenericBoard` works out where every pile and card is. Drawing and
  pointer hits use the same geometry, chosen by the game's `DesktopProfile`.
- `host.rs` holds what the window shares with the table: the menu commands, the
  keys, the confirmation dialogs, and `Projection`, which turns window
  coordinates into board coordinates.
- `main.rs` selects the interface and handles shared session commands.
  `window.rs` holds the graphical loop. `open_dialog.rs` says what lies over the table:
  one dialog at a time, which takes all input. `menu_frame.rs` carries out the menu
  choices, and `deal_ledger.rs` writes down deals that were lost, given up or won.
- `board_frame.rs` runs a frame as dispatch, tick and draw. `board_render.rs`
  draws the board.
- `toolkit` and `ui` hold the dialogs. They reach Macroquad only through
  `toolkit/adapter.rs`, and a test guards that.
- `tui`, behind the Cargo feature of that name, plays on the same `GenericTable` in
  a terminal. `tui/board.rs` turns the places from `GenericBoard` into character
  cells. Both interfaces map keyboard input to `host::PlayKey`. Board
  coordinates use `glam` vectors. With the window disabled, `geometry.rs`
  supplies rectangle operations for layout and hit testing without Macroquad.
- `sound::Player` selects effects and uses the table clock to pace them.
  [Audio](../crates/solgame-app/src/audio.rs) accepts cues without blocking
  the game. The native worker uses `aplay` or `paplay` and the browser uses Web Audio.
  Tests can record cues in memory without starting either backend.
- `art` draws cards and text. Text goes through `art::words` and its siblings.

### Files

[FilePicker](../crates/solgame-app/src/file_picker.rs) handles external file
selection, drops and backup exports. Desktop dialogs browse folders with
`FileList`. Browser dialogs request a file and poll for a result. Only the
dialog that requested a file consumes it. Cancelling leaves the preview intact.

Use [Storage](../crates/solgame-app/src/files.rs) for bounded reads, atomic
replacement, removal and listing. Desktop and terminal builds use `FileStorage`.
The browser uses `MemoryStorage` with a callback that queues changes for IndexedDB.
A successful replacement updates the in-memory file immediately. The page reports
any later transaction failure. Tests can pass an isolated store without a callback.

`History::with_storage` accepts a shared store for all history operations.
`Storage::create_once` publishes a complete record under an unused name. The
native store links a synced temporary file and the memory store holds its lock
through insertion. History checks existing wins for an exact match and limits
directory scans even when entries have invalid names.

Checkpoint locks and settings that deliberately follow links still use the
lower-level operations in `files.rs`.
Both APIs see the same files on each platform.

`appearance/config_fs.rs` reads and writes the settings files, and replaces each
in one step. `resume.rs` keeps
unfinished deals and `history.rs` finished ones. A new player file must also be
listed in `backup.rs`, or it is missing from backups. Debug builds stop if a
settings file is not.

## Tests

- `crates/solgame-core/tests` plays the games: deals, legal and illegal moves,
  endings and replays, usually one file for a group of related games.
- `stable_deals.rs` records fingerprints for the oldest games, a few seeds and one
  line of play each. It catches a changed deal or changed legal actions along those
  lines only.
- The registry's own tests check every game's ID, text and layout.
- `crates/solgame-app` tests the table, the files and the dialogs without a window.
  Use the [Linux playtest](linux-playtest.md) for what must be seen.

To show that a refactoring leaves all games alone, print every
`registry::entries()` spec and metadata with `{:?}` before and after, and compare
the two files.
