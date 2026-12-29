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
| `--tui` | Show [the whole window in the terminal](#the-whole-window-in-a-terminal), or play with text if that does not work there |
| `--tui-simple` | Play in the terminal with text only |
| `--server` | Serve the browser version on this computer, at <http://localhost:8000/> |
| `--web` | The same, and open it in the default browser |
| `--port`, `--host` | Another port or address for `--server` and `--web` |

For example `cargo run --locked -p solgame-app -- --tui`. `--help` lists the rest.
You can also [build only one of them](docs/development.md#choose-what-to-build).

### In a terminal

Use a UTF-8 terminal with 256 colours and at least 80 × 24 cells. Press
**?** for shortcuts. The terminal and desktop apps share saves and history.

`--tui-graphics` adds pictures of the cards to the text mode, with the window's English-pattern faces and
Royal Blue back. Solgame probes for Kitty or Sixel image
protocols before starting input. iTerm2 itself is
recognised by name. For another iTerm2-compatible terminal use
`--tui-graphics=iterm2`: this protocol has no equivalent graphics capability
reply and relies on terminal environment hints plus a valid cell-size reply. Terminal multiplexers (tmux, GNU Screen)
use text without changing passthrough settings. Unavailable protocols, very
small terminals and image-encoding failures keep the text board. Kitty also
requires ANSI colour for its image placements: unset a nonempty `NO_COLOR`
to use it. A title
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

Experimental shared card-scene painter (#1202): use `SOLGAME_SHARED_CARD_SCENE=1` in front of either graphical launch.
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

### The whole window in a terminal

On Linux, a terminal with Kitty graphics can show the ordinary window, with its
menus, dialogs, hint arrows and animations:

```sh
cargo run --locked -p solgame-app -- --tui
```

It needs `Xvfb`, on which the window is drawn out of sight, and a terminal that
accepts compressed Kitty images. Without them Solgame says why and plays with text. The
window uses your own saves, history and settings. Only the parts of the picture that
change are sent.

- There is no sound, screen reader or file dropping, and links do not open. Text you
  copy stays inside the window.
- Only ASCII characters can be typed.
- Ctrl+Q and Ctrl+C both save the deal and quit.

Options, for this mode only:

| Option | Effect |
| --- | --- |
| `--full-gui-gpu` | Draw on the graphics card. Falls back to drawing in software. |
| `--full-gui-baseline` | Send whole pictures of a smaller window, in case the picture is wrong. This is chosen by itself in terminals that cannot change part of a picture, such as Kitty 0.32. |
| `--herdr-right-click` | Let right-click reach the game in Herdr, as above. |

Set `SOLGAME_FRAME_STATS=1` to see how much was drawn and sent. The graphics card
mode uses a [patched copy of Miniquad](vendor/miniquad-0.4.11/SOLGAME-PATCHES.md).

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
