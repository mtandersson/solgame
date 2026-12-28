# Solgame

Solgame is a native Rust solitaire project for Linux. The first milestone is
draw-one Klondike: a complete deal playable by mouse or keyboard. Follow the
[playable-game epic](../../issues/1) and the [open issues](../../issues) for
implementation status and the roadmap.

## Run locally

With Nix flakes enabled and [direnv](https://direnv.net/docs/hook.html) plus
[nix-direnv](https://github.com/nix-community/nix-direnv) already hooked into your
shell, review the checked-in `.envrc` and `flake.nix`, then run once from the clone:

```sh
direnv allow
```

The pinned development shell loads when you enter the repository and unloads
when you leave it. Verify the toolchain and start Solgame:

```sh
direnv exec . sh -c 'cargo --version && rustc --version'
cargo run --locked -p solgame-app
```

Without a direnv hook, use the same shell explicitly:

```sh
nix develop --no-write-lock-file -c cargo run --locked -p solgame-app
```

The flake supplies Cargo, rustc, rustfmt, Clippy, pkg-config, and Linux
X11/Wayland/OpenGL/audio libraries on x86-64 and AArch64. On Linux, Pango and Cairo
draw the text, with the font of the system. They have to be installed: most
desktops have them, and a build outside the shell needs their development files
(`libpango1.0-dev` on Debian and Ubuntu). [Leave them out](#choose-what-to-build)
if you don't want them. This is a development
shell, not a system-wide Rust installation. Playing still requires a graphical
Linux desktop and working graphics drivers; the rules tests need no display.

### Choose what to build

A normal build has everything except [play in a terminal](#in-a-terminal). These
Cargo features of `solgame-app` decide:

| Feature | On by default | What it adds |
| --- | --- | --- |
| `window` | yes | The game in a window |
| `system-text` | yes | Text drawn by the system, on Linux with Pango and Cairo. Without it, the bundled DejaVu Sans draws all text, and has no Chinese or Japanese, for example |
| `screen-reader` | yes | [Screen reader support](docs/accessibility-screen-reader.md) on Linux and macOS |
| `tui` | no | Play in a terminal |

To leave something out, turn off the defaults and name what to keep:

```sh
# A window, without Pango and Cairo
cargo build --locked --release -p solgame-app --no-default-features --features window,screen-reader
# Only the terminal: a small program that needs no graphics, Pango or Cairo
cargo build --locked --release -p solgame-app --no-default-features --features tui
```

The browser always draws text and supports screen readers in its own way.

### Browser version

Solgame also runs in a current desktop browser with WebGL. Inside the development
shell, build it and serve it on your own computer:

```sh
./scripts/build-web.sh --serve
```

Then open <http://localhost:8000/>. Without `--serve` the page is only built, into
`target/web`. Games, settings, statistics and notes are kept in that browser on
that computer, and the deal on the table is saved after every move. Clearing the
browser's site data removes them. Only one tab can play at a time. The browser
closes its own tabs, so Exit is left out, and it keeps Ctrl+T and Ctrl+W to
itself: there **Ctrl+A** toggles the toolbar and **Ctrl+V** changes Auto on new
deals.
What differs from the desktop lives in `web/index.html` and, in
`crates/solgame-app/src`, `platform.rs` and `files.rs` (files held in memory
and copied to browser storage).
Use `files` instead of `std::fs` for anything the player keeps. Phones and tablets are not supported.

### In a terminal

Built with the feature `tui`, Solgame can also be played in a terminal:

```sh
cargo run --locked -p solgame-app --features tui -- --tui
```

It plays every game, with keyboard or mouse, and shares its saved deals, history
and settings with the window. Press **?** for the keys. The terminal needs 256
colours and UTF-8, and 80 by 24 characters or more. Large tables scroll. Without
the feature, nothing of this is built. A program
[built without the window](#choose-what-to-build) starts in the terminal by itself,
without `--tui`.

### Window name in development builds

The window title is `Solgame`. On Linux the window also sets its X11 `WM_CLASS`
(instance and class) and Wayland `app_id` to `Solgame`, so panels, docks and task
switchers show and group it under that name instead of Miniquad's default
`miniquad-application`. The desktop entry uses `StartupWMClass=Solgame`. Checked on X11 (Xvfb, reading `WM_CLASS`); not yet checked on
a real Wayland session, GNOME, KDE, macOS or Windows, where the app name still comes from
the executable or bundle (`solgame`) and is unchanged.

### Icon and desktop entry

All icons come from `artwork/icon/solgame.svg`. The game paints its window icon from
it, and the browser version uses it as it is. On Wayland the icon comes from an
installed desktop entry instead. The Nix package installs both that and the icon:

```sh
nix profile install .
```

Outside NixOS, a Nix program does not find the graphics driver of the system by itself;
start it through a wrapper such as nixGL there.

Other packages can install `linux/Solgame.desktop` in `share/applications` and the
drawing as `share/icons/hicolor/scalable/apps/solgame.svg`.

## Structure

- `crates/solgame-core`: cards, legal moves, deterministic deals and undo.
  No rendering or input dependencies.
- `crates/solgame-app`: desktop window, input, layout and drawing.

Keep all rule decisions in the core. Input asks the engine to make a move;
rendering presents the resulting state. Use original artwork and text, or
document source and licence before introducing third-party materials.

## Development checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked -p solgame-app
cargo check --locked --target wasm32-unknown-unknown -p solgame-app --bin solgame
cargo clippy --locked -p solgame-app --features tui --all-targets -- -D warnings
cargo test --locked -p solgame-app --features tui --bin solgame tui::
cargo clippy --locked -p solgame-app --no-default-features --features tui -- -D warnings
cargo clippy --locked -p solgame-app --no-default-features --features window --all-targets -- -D warnings
```

While you work, leave out the slowest tests, which play every game or search for
wins. The rest take well under a minute. Run all of them before merging.

```sh
cargo test --locked --workspace -- --skip every_ --skip _won --skip written_rules --skip dead_end
```

Cargo forbids unsafe code in solgame-core and denies it by default in
solgame-app. Keep exceptions local to the function or foreign declaration
that needs them. Use `#[expect(unsafe_code)]` and explain the safety
conditions immediately above each unsafe block with a `// SAFETY:` comment.

For browser changes, also run the target-specific safety lints and buffer tests.

```sh
cargo clippy --locked -p solgame-app --target wasm32-unknown-unknown --lib --bin solgame -- -D warnings
node scripts/test-web-buffers.mjs
```

Deploy the page and WebAssembly module together. JavaScript must validate
the destination lengths before writing and release all views of Rust buffers
before returning.

On the initial bootstrap only, if no lockfile is present, run
`cargo generate-lockfile` before the checks above. CI also publishes its
resolved `Cargo.lock` as the **solgame-cargo-lock** artifact for review;
subsequent builds should use the committed lockfile.

Link pull requests to their issue, describe how to test the change, and use
Conventional Commit titles. Keep Cargo.lock and flake.lock in version
control so builds use the recorded dependency versions.

## Playing

See the [player’s guide](docs/playing.md) for controls, game rules, saved
deals, statistics and accessibility options.

## License

The Solgame source code is licensed under the [GNU General Public License,
version 3 only](LICENSE) (`GPL-3.0-only`).

Third-party material retains its own terms. See the [card artwork credits and
licenses](crates/solgame-app/assets/cards/README.md) and [bundled font license
and credits](crates/solgame-app/assets/fonts/README.md). Dependencies remain
under their respective licenses.
