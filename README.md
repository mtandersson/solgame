# Solgame

Solgame is a solitaire collection written in Rust. Its [catalog](crates/solgame-core/src/engine/registry.rs)
includes **1,000 built-in games and variants**, from Klondike, FreeCell and
Spider to Pyramid, Golf, Yukon and Memory. Play in a desktop window, in a
terminal or in a desktop browser.

**[Try it in your browser](https://sol.andersson.im/)**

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

## Install

Download Solgame from [GitHub Releases](https://github.com/mtandersson/solgame/releases).

| File | For |
| --- | --- |
| `Solgame-x86_64.AppImage` | Linux. Make it executable (`chmod +x`) and start it |
| `Solgame-x86_64.flatpak` | Linux with Flatpak: `flatpak install --user ./Solgame-x86_64.flatpak` |
| `solgame-Linux-X64.tar.gz` | Linux. Unpack it and start `bin/solgame` |
| `Solgame-macOS-ARM64.dmg` | macOS 12 or later on Apple silicon. Open it and drag Solgame to Applications |
| `solgame-Windows-X64.zip` | Windows. Unpack it and start `solgame.exe` |

The AppImage and the archive need glibc 2.39 (Ubuntu 24.04 or as new), Pango and
Cairo, which most desktops have. If the AppImage asks for FUSE, start it with
`--appimage-extract-and-run`. The Flatpak reads your Pictures folder and saves
backups in Downloads. It cannot serve the browser version or show the whole
window in a terminal. The programs are not signed by
Microsoft or Apple, so Windows and macOS may warn or refuse at the first start. On
macOS, Solgame then updates itself. Elsewhere, download the new file.

With Nix, run `nix run github:mtandersson/solgame`.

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

The rest of this section is about text, as with `--tui-simple`. Tables that do not fit
scroll to the focused pile. Click cards, or drag a card or run to its destination; an
invalid drop leaves the game unchanged. A short right click uses the desktop's
quick-move settings (foundation first if both are enabled). A long press does not
move a card, and does not show where it fits.

In [Herdr](https://herdr.dev), right-clicks go to the game while it runs, in every
terminal mode, and open Herdr's pane menu again when it exits. Meanwhile the menu
is on the frame of the pane. With `--herdr-right-click` the pane keeps sending them
to the programs in it, as it also does if the game is killed; `herdr pane input --right-click herdr --current` undoes that.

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
