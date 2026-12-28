# Solgame

Solgame is a solitaire collection written in Rust. Its [catalog](crates/solgame-core/src/engine/registry.rs)
includes **1,000 built-in games and variants**, from Klondike, FreeCell and
Spider to Pyramid, Golf, Yukon and Memory. Play in a desktop window, in a
terminal or in a desktop browser.

## Find a game

Press **F10** to open the game library. Type a name to search and press
**Enter** to play. In the desktop app and browser you can also try **For
beginners** or filter by difficulty and number of decks. On the desktop,
**F1** opens help at the table and **F5** shows your statistics.

- Pick up a saved deal, replay a past game or try the daily patience.
- In the desktop app or browser, select a game that supports custom rules
  and press **F8** in the library.
  Give your variant a name and keep its saves and statistics separate.
- Play with the keyboard or mouse. Adjust zoom, contrast, motion, card faces
  and table backgrounds in the desktop app.

See the [player’s guide](docs/playing.md) for controls, scoring, backups and
sharing deals. The [screen reader guide](docs/accessibility-screen-reader.md)
covers Orca on Linux, VoiceOver on macOS and browser support.

## Run locally

From the repository root on Linux (x86-64 or AArch64), use Nix with flakes
enabled to enter the development shell and launch the desktop app.

```sh
nix develop
cargo run --locked -p solgame-app
```

With Rust and the [native dependencies](docs/development.md#run-locally)
installed, you can run the Cargo command directly. The default build uses
Pango and Cairo for text on Linux.

This one program has every way to play. Without options it opens the window, or
plays in the terminal when there is no graphical environment.

| Option | What it does |
| --- | --- |
| `--tui` | Play in the terminal, with card pictures if it can show them |
| `--tui-simple` | Play in the terminal with text only |
| `--server` | Serve the browser version on this computer, at <http://localhost:8000/> |
| `--web` | The same, and open it in the default browser |
| `--port`, `--host` | Another port or address for `--server` and `--web` |

For example `cargo run --locked -p solgame-app -- --tui`. `--help` lists the rest.
You can also [build only one of them](docs/development.md#choose-what-to-build).

### In a terminal

Use a UTF-8 terminal with 256 colours and at least 80 × 24 cells. Press
**?** for shortcuts. The terminal and desktop apps share saves and history.

Terminals that show pictures get the window's English-pattern card faces and
Royal Blue back. Solgame probes for Kitty or Sixel image
protocols before starting input. iTerm2 itself is
recognised by name. For another iTerm2-compatible terminal use
`--tui-graphics=iterm2`: this protocol has no equivalent graphics capability
reply and relies on terminal environment hints plus a valid cell-size reply. Terminal multiplexers (tmux, GNU Screen)
use text without changing passthrough settings. Unavailable protocols, very
small terminals and image-encoding failures keep the text board. Kitty also
requires ANSI colour for its image placements: unset a nonempty `NO_COLOR`
to use it. With `--tui-graphics` a title
suffix shows `[graphics]` or `[text: reason]`. Larger panes use a centered,
bounded image instead of disabling graphics (Sixel uses a conservative
1000 × 1000 pixel maximum to avoid clipping in XTerm). Dense tables scroll to the
keyboard-focused pile. Click cards or drag a liftable card/stack to its
destination; an invalid drop leaves the game unchanged. Kitty moves a small
cached card/stack image over the existing board, including a target marker,
instead of resending the full board on every mouse motion. Sixel and iTerm2
limit drag preview updates to ten per second and apply releases immediately.
Both modes use the same game controller and keyboard shortcuts. A short right
click uses the desktop's configured foundation/tableau quick-move settings
(foundation first if both enabled). A long press does not move a card; the
desktop's fit-cue overlay is not shown in the terminal.
Herdr reserves right-click for its pane menu by default. Launch Solgame with
`--herdr-right-click` alongside the terminal arguments to opt in to forwarding
for the verified calling Herdr pane. This pane setting persists for later
mouse-aware apps; Herdr does not expose its previous value for safe automatic
restoration. Without the flag Solgame never changes that setting. You can also
run `herdr pane input --right-click pane --current` manually from that pane,
and restore Herdr's menu with `herdr pane input --right-click herdr --current`.
The flag is optional and has no effect outside a verified Herdr pane. The graphical mode uses a fixed
artwork set; it does not yet support the desktop theme chooser or animations.

Experimental shared card-scene painter (#1202): on the experiment branch only,
use `SOLGAME_SHARED_CARD_SCENE=1` in front of either graphical launch.
The same visible-card layer painter supplies rounded paper, shadows, backs,
empty outlines and focus/selection/hint artwork to the GPU texture cache and
the terminal pixel compositor. It intentionally uses one fixed English/blue
deck and felt palette, without changing your saved look. Desktop high contrast
continues using the normal renderer. Terminal cell projection, counts, text,
Kitty overlay movement and input are unchanged; desktop motion poses,
short exposed-card labels, hint arrows and chrome are still its own. This is
a visual experiment, not yet full renderer or theme parity. Remove the variable
to restore the regular rendering.

```sh
SOLGAME_SHARED_CARD_SCENE=1 cargo run --locked -p solgame-app -- --seed 42
SOLGAME_SHARED_CARD_SCENE=1 cargo run --locked -p solgame-app --no-default-features --features tui-graphics -- --tui-graphics --seed 42
```

### Experimental full GUI in a terminal (Linux only)

Unlike the card-only pilot, this mode runs the exact desktop GUI/controller on
an authenticated, private Xvfb display and streams its complete framebuffer to
an explicitly negotiated Kitty terminal with compressed image support. The
main menu, in-game dialogs, help, hint arrows and desktop card animations are
therefore drawn by the existing GUI, not recreated in Ratatui. By default it uses software
OpenGL under Xvfb; an optional experimental hardware source is described below.

```sh
nix develop -c cargo run --locked -p solgame-app --features tui-graphics -- --tui-full-gui --seed 36
```

Add `--herdr-right-click` only when explicitly opting into Herdr's scoped
right-click forwarding. This is a separate **disposable test profile** (no
import, persistent saves/history, or changes to your regular profile). Host
browser links, restart, audio, and screen reader integration are unavailable;
clipboard stays inside the private display. The first prototype forwards ASCII
keyboard commands, click/drag, scroll and modifiers, not desktop file drops or
full Unicode/IME input. Ordered mouse and key events have a short best-effort
GUI-frame dwell (not a hard real-time acknowledgement). Severe input overload
cancels pending gestures rather than replaying stale clicks. The GUI fills the
terminal pane, and resize changes the same private GUI window and its input
projection without starting a new game; oversized panes scale the image to
fit a bounded 3840×2160 virtual framebuffer.
Ctrl+C ends the experiment, Ctrl+Q follows the normal GUI exit. Ordinary
interrupt/termination signals after successful GUI startup also run cleanup;
SIGKILL, interruption during startup or machine failure
may leave temporary files or terminal state behind. The child lifeline and
private X server still keep normal shutdown independent of the desktop. The bridge
captures the newest frame at up to approximately 30 reads per second, compares
cell-aligned native pixel tiles, then losslessly compresses **only changed
rectangles**. It edits stable, cell-aligned Kitty root-image bands in place
in a synchronized update; no image-ID swap, terminal clear or retransmission
of unchanged pixels during ordinary rendering. Each band is bounded below
8 MiB raw, because Herdr 0.9.5 can acknowledge a single oversized root but
fail to display it on a near-4K pane. The whole native-resolution framebuffer
is retained, split only for terminal transport. (The existing GUI still renders normally; this
optimization is in the terminal transport.) The capture limit is not guaranteed
display FPS. Xvfb and a negotiated compressed Kitty graphics protocol are
required; otherwise ordinary text mode starts before any GUI game begins.
In-place transport requires a successful edit probe and actual-size initial
upload/placement acknowledgments (which still cannot certify outer rendering
through a multiplexer). If that negotiation fails, the same GUI falls back
to the original bounded 1280×960 full-frame Unicode-placeholder graphics.
To force that known-good diagnostic mode, append `--full-gui-baseline` to the
command above. That smaller fallback is centered rather than full-pane.
The ordinary GUI and text/card-only terminal modes remain unchanged.

#### Experimental hardware framebuffer source

On Linux with a compatible hardware EGL/GLES driver, append
`--full-gui-gpu` (it also works with `--full-gui-baseline` for diagnosing
terminal transport). This runs the same GUI in an EGL pbuffer, with Xvfb
retained solely for input, focus and window geometry. The renderer produces
frames at most 60 times a second without vsync; the bridge requests fresh
pixels at its existing bounded capture rate. It does not read X11 window
pixels on the GPU path. One outstanding request and a private Unix socket
carry RGBA pixels directly to the existing terminal transport.

This prototype vendors the exact Miniquad dependency with a small,
Linux-only patch (see [upstream details](vendor/miniquad-0.4.11/SOLGAME-PATCHES.md)).
It is not a generally portable final offscreen backend or a new rendering
engine. It uses the installed driver and render devices, without changing
system settings; a missing/unsupported GPU or known software renderer
detected during startup causes a fresh private Xvfb software fallback before
the player sees a game. Mid-session source failure exits rather than silently
restarting a visible game. The selected GL renderer or fallback reason is
reported when the terminal is restored. The normal GUI remains on the
existing upstream backend; GPU mode is explicitly opt-in. The same
disposable-profile/input/terminal limitations described above apply.

### In a browser

```sh
cargo run --locked -p solgame-app -- --web
```

Use a desktop browser with WebGL. Saves and
settings live in that browser. Clearing site data removes them,
and another `--port` has its own. Phones and
tablets are unsupported.

## Development checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

The [development guide](docs/development.md) covers build features, Linux
installation and additional checks for the terminal and browser. To add
a game, start with [Adding a patience](docs/adding-a-patience.md).

See [Contributing](CONTRIBUTING.md) for pull requests and [Security](SECURITY.md) for private reports.

## License

The Solgame source code is licensed under the [GNU General Public License,
version 3 only](LICENSE) (`GPL-3.0-only`).

Third-party material retains its own terms. See the [card artwork credits and
licenses](crates/solgame-app/assets/cards/README.md) and [bundled font license
and credits](crates/solgame-app/assets/fonts/README.md). Dependencies remain
under their respective licenses.
