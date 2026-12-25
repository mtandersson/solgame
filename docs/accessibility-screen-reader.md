# Screen reader support (#183, #1037)

## Desktop and browser preview

On Linux start Orca, or on macOS enable VoiceOver. From the repository root
run the following command (inside `nix develop` on Linux).

```sh
cargo run --locked --features screen-reader --bin solgame
```

The desktop feature is off by default. The original `accesskit` flag remains
an alias. For a disposable Klondike Draw 1 deal append `-- --seed 5`.
Without a seed, the opening chooser announces the selected game. Press
Enter to start it. When a saved deal is offered, Enter continues it and N
replaces it with a new deal.

### Linux

AccessKit publishes a window, dialog focus and a polite status region over
the native AT-SPI bus. An initially empty region lets the first focus sentence
arrive as a change. The adapter only requests game text while active and
focused. Consecutive commands with identical results alternate an invisible
word joiner in the label. Redraws alone leave the label unchanged.

The window also lists what stands on it, so that Orca's flat review can
look around:

- the menus and the toolbar, whose buttons can be pressed through AT-SPI
- every pile with its number of cards, and the cards on it that are turned up
- in a dialog or an open menu, its words and controls instead of the table

`screen_reader/scene.rs` collects these while the frame is drawn, and only
while a screen reader listens. `art::words` notes each text, and the shared
panel, button and focus ring note themselves, so a new dialog built from them
needs nothing more. Where the words on a row don't tell enough, or only colour
shows the focus, call `scene::row` or `scene::named`. Piles come from the rules
engine through `announcer::pile_phrase`, which only counts the cards that are
turned down.

In a dialog, focus follows the keyboard from control to control. On the table
it stays on the window, and the status region speaks, so that no move is read
twice. A hint is spoken with its cards and piles.

Places are given within the window. Mouse review also needs the place of the
window on the screen, which Miniquad does not tell reliably on X11, and Wayland
does not tell at all.

### macOS

Solgame posts AppKit's `NSAccessibilityAnnouncementRequestedNotification`
on the key window when VoiceOver is enabled. Each new command can post a
fresh notification with the same text. No custom speech engine is needed.
Miniquad 0.4.11 makes its view first responder and shows the window before
Solgame runs. This is too late for AccessKit's macOS subclassing adapter.

The native path has been type-checked for Apple Silicon and Intel. Test on a
Mac with VoiceOver, including switching windows and enabling VoiceOver in
the middle of a deal. Check that the selected game, each action and the
return from Help are spoken once.

### Browser

Run `nix develop -c bash scripts/build-web.sh --serve` and open the local
page. Web builds include a polite, atomic ARIA status region. It stays
inside the fullscreen container while keyboard focus stays on the canvas.
The page copies UTF-8 from Wasm into plain text. Deploy the new page and
Wasm together. Run `node scripts/test-web-buffers.mjs` to check the imports.

The game area has the ARIA application role so that Orca enters focus mode
and passes game keys to the canvas. Chromium exposed the status region in
its accessibility tree in windowed and fullscreen modes. With Chromium in
Xvfb, Orca logged speech requests for the chooser, initial position, draw,
cancellation, waste and a second draw after entering fullscreen.

### Controls and scope

Try D to draw, U to undo, Tab to move between piles, Up and Down to move
within an exposed run, Enter to select, and Escape to cancel. F1 moves focus
to the Help dialog. Dismissing it restores the board announcement.
The keyboard stops at the first exposed card in a Klondike column. The
announcer tests cover concealed cards that the keyboard cannot reach.

On macOS and in the browser only the results and the dialog titles are
announced. Windows waits for a window handle from Miniquad, see below.

### Linux verification

Orca 51.1 ran in an isolated Xvfb session with a private D-Bus and AT-SPI
registry. A keyboard replay of `crates/solgame-core/tests/fixtures/seed-5.replay`
won the deal. The initial position and 839 keystrokes produced 840 AT-SPI
announcements. Each matched one Orca `SPEECH: Speak` entry in order. Separate
checks covered undo, selection cancellation, Help and startup without a bus.

With the items in place, a script played the same deal to a win through Orca
46.1. It read only the status region and the piles listed over AT-SPI, and
checked after each move that the piles hold 52 cards and that no card that is
turned down has a name. Menus, Options, the library, statistics, the daily
patience, the card overview, notes, backup, saving and Pause were opened and
walked through with the keyboard, and each control was read when it got focus.

This checks the text passed to speech synthesis. A player should still try a
deal by ear on a regular desktop to assess pacing, interruptions and navigation.

## Original assessment

Solgame draws its own interface with Macroquad and Miniquad. Without an
accessibility bridge, screen readers see one opaque window.

## Options considered
1. **AccessKit adapters** (`accesskit_unix`, `accesskit_macos`, `accesskit_windows`).
   The right long-term answer: we publish a small tree (toolbar buttons, piles, the
   focused card, a status line) and the platform bridges expose it. Cost: the adapters
   need the native window handle and event hooks (winit-style integration). Miniquad
   does not hand these out on every platform, so we would need a Miniquad fork/patch or
   a window-backend change. Treat as a spike, not a quick win.
2. **Announce through a text-to-speech or notification bridge** (speech-dispatcher on
   Linux, `NSSpeechSynthesizer`/`AVSpeechSynthesizer`, SAPI). Needs no window
   integration and is independent of the screen reader, but duplicates what a screen
   reader user already has configured, and a live region is the better channel.
3. **Live text channel without a window tree**: write each announcement (focused card,
   last move, win) to one place any front end can consume. Cheap now, and it is exactly
   what both option 1 (live region) and option 2 (speak) need.

## Recommendation
Do option 3 first, then option 1 once Miniquad access is confirmed.
- Add an `Announcer` in the app that turns focus changes and moves into short sentences
  ("Seven of hearts, column 3, face up", "Moved to foundation"), reusing the card names
  the terminal front end already prints.
- Show the latest announcement in the status bar, so low-vision users benefit now.
- Spike AccessKit behind a cargo feature: expose the window root plus one live-region
  node fed by the announcer. Only then model piles and cards as nodes.
- Keep everything optional and off the hot path; no change to game rules.

## Status

Step 1 is in: `announcer.rs` builds the sentences (card names, "column 3", "hearts
foundation", "Moved Ace of hearts to hearts foundation", face-down cards named by place
only) from the engine's `RuleGame` and `Event`s. `GenericTable::announcement()` returns
the last move while it is fresh followed by where focus is, rebuilt only when focus,
selection or the board changes, and the status bar shows it after the usual message.
The native Klondike, FreeCell, Spider and Pyramid tables use the same sentences:
each maps its own focus (`Spot`) to an engine zone and card (`announcer::at`) and
asks an `announcer::Voice`, which remembers the move sentences that
`feedback::applied` collects from every applied action and keeps a sentence tied to
the focus the player had when the move finished. Golf runs on `GenericTable`, so it
shares that path directly. A move sentence replaces the table's own "Moved." or
"Stock played." message in the status bar; rejections such as "Not a legal move."
still show. Resuming a saved deal clears the remembered sentences so the last
replayed move is not announced as new.

## Desktop acceptance checks for the bridge

Test with Orca on Linux and a disposable draw-one deal. Tab from stock to
waste, focus a face-down card, select an exposed run, cancel it, and undo a
move. Announce the pile and visible card or count, keeping concealed ranks
private. Send one result per action and suppress duplicate announcements
during redraws, camera scrolling, and animation. When a dialog opens, move
accessible focus into it and restore the previous pile on dismissal.

The current magnifier changes the camera transform. An AccessKit adapter
will need the same transform for node bounds and should scroll a newly
focused node into view. The magnifier alone supplies no accessible tree.

## AccessKit spike findings (#462)

Checked against the vendored sources (`miniquad` 0.4.11 as locked, `macroquad` 0.4.16)
and the published AccessKit crates (`accesskit_unix` 0.24, `accesskit_macos` 0.27,
`accesskit_windows` 0.35). The table below records the original API review. See the Linux verification above for the subsequent Orca run.

**What Miniquad gives us.** The only native-handle accessor in `miniquad::window` is
`apple_view()` (and `apple_view_ctrl()` on iOS), behind `target_vendor = "apple"`. There
is no public accessor for the X11 display/window, the Wayland surface or the Windows
`HWND`; the Linux backends load libX11/libwayland dynamically and keep them private.

| Platform | Adapter | What it needs | Verdict |
|---|---|---|---|
| Linux (AT-SPI) | `accesskit_unix::Adapter::new(activation, action, deactivation)` | No window handle. Optionally `set_root_window_bounds` (X11 only, for mouse review) and `update_window_focus_state` | **Go.** We can drive it from our own loop with the focus state we already track. Bounds can be skipped or approximated at first. |
| macOS | `accesskit_macos::SubclassingAdapter::new(view, ...)` | An `NSView*` | The view is available too late for safe subclassing. See the AppKit path above. |
| Windows | `accesskit_windows::SubclassingAdapter::new(hwnd, ...)` | An `HWND`, and construction before the window is first shown (it panics if visible) | **No-go as is.** Miniquad exposes no `HWND`, and our code only runs after the window exists. Needs a small Miniquad patch or fork that exposes the handle (and ideally a hook before show), or the bridge is skipped on Windows until then. |

Next, verify native announcements with VoiceOver.
