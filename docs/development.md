# Building and developing Solgame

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
| `screen-reader` | yes | [Screen reader support](accessibility-screen-reader.md) on Linux and macOS |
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
`target/web`. When site storage is available, games, settings, statistics and notes are kept in that browser on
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

For a terminal without a graphical session, build with only `tui`. This
excludes Macroquad, Miniquad and the card artwork build step.

```sh
cargo run --locked -p solgame-app --no-default-features --features tui
```

To include both interfaces, keep the default features and select the terminal
at launch:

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
- `crates/solgame-app`: desktop, terminal and browser interfaces, input and storage.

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
cargo clippy --locked -p solgame-app --no-default-features --features tui --all-targets -- -D warnings
./scripts/check-terminal.sh
cargo clippy --locked -p solgame-app --no-default-features --features window --all-targets -- -D warnings
```

While you work, leave out the slowest tests, which play every game or search for
wins. Run all of them before merging.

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

Link pull requests to their issue, describe how to test the change, and use
Conventional Commit titles. Keep Cargo.lock and flake.lock in version
control so builds use the recorded dependency versions.

## Distributing a build

Build from a clean Git checkout of a published commit. The web build puts
licences and a source archive link in `target/web/licenses/index.html`.
The Nix package installs the same notices under `share/doc/solgame/`.
Before publishing either build, verify that the archive link is accessible
to recipients and matches the distributed revision. For a local build
without a revision, provide the matching source alongside the build.

Run `python3 scripts/test-library-licenses.py` after changing the generator.
If Cargo lacks a licence file, see [upstream notices](../scripts/licenses/README.md).

### Experimental full-GUI terminal adapter contracts

The experimental full-GUI terminal runs the ordinary Solgame GUI in a private
child, not a second game or a second set of dialogs. The parent projects the
terminal cells into the virtual framebuffer, forwards input, and presents the
child's frames. The internal `framebuffer/contract.rs` isolates the
`FrameSource`, `InputSink`, `OffscreenSession` and `FrameOutput` boundaries.
Packed raw frames identify channel and row order without depending on an X11
type; the Linux adapter maps its verified X11 visuals at the capture boundary.
Terminal events become typed inputs carrying projected pixel positions and
modifiers before arriving at the adapter. The existing Linux ordered queue,
focus cancellation, resize, child lifetime and cursor restoration remain in
place.

The GPU transport continues using the unchanged MQFP1 (v1) handshake and
bounded RGBA frame header with authenticated Unix sockets. Header decoding is
shared independently of the connection and rejects mismatched lengths and
dimensions before allocation. The portable input types are not a new wire
protocol. A future backend must define/version any input serialisation,
acknowledge resize/input generations, and dispatch to the same GUI event
handler without global input injection. This extraction does **not** implement
or certify macOS or Windows offscreen rendering; the only operational adapter
remains the experimental Linux Xvfb/EGL path.
