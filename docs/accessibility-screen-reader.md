# Screen reader support (#183, #1037)

## Linux preview

Start Orca and run a disposable Klondike Draw 1 deal from the repository root.

```sh
nix develop -c cargo run --locked --features accesskit --bin solgame -- --seed 5
```

The feature is off by default. Only Linux builds with the feature include
AccessKit. The main table publishes a window and a polite status region over
AT-SPI. The adapter starts with an empty region so the first focus sentence
arrives as a change. The game builds updates on the render thread while the
adapter is active and the window has focus. Consecutive commands with the same
result alternate an invisible word joiner in the label. Redraws alone leave
the label unchanged.

Try D to draw, U to undo, Tab to move between piles, Up and Down to move
within an exposed run, Enter to select, and Escape to cancel. F1 moves focus
to the Help dialog. Dismissing it restores the board announcement.
The keyboard stops at the first exposed card in a Klondike column. The
announcer tests cover concealed cards that the keyboard cannot reach.

This is a live region preview. Dialog titles provide basic orientation.
Individual controls, piles, cards, the opening chooser and screen coordinates
for mouse review still need accessible nodes or bounds. The feature does
not yet provide a macOS, Windows or browser adapter.

### Linux verification

Orca 51.1 ran in an isolated Xvfb session with a private D-Bus and AT-SPI
registry. A keyboard replay of `crates/solgame-core/tests/fixtures/seed-5.replay`
won the deal. The initial position and 839 keystrokes produced 840 AT-SPI
announcements. Each matched one Orca `SPEECH: Speak` entry in order. Separate
checks covered undo, selection cancellation, Help and startup without a bus.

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
| macOS | `accesskit_macos::SubclassingAdapter::new(view, ...)` | An `NSView*` | **Go.** `miniquad::window::apple_view()` returns it. |
| Windows | `accesskit_windows::SubclassingAdapter::new(hwnd, ...)` | An `HWND`, and construction before the window is first shown (it panics if visible) | **No-go as is.** Miniquad exposes no `HWND`, and our code only runs after the window exists. Needs a small Miniquad patch or fork that exposes the handle (and ideally a hook before show), or the bridge is skipped on Windows until then. |

Next, expose toolbar controls, piles, cards and dialog contents with bounds
that follow the magnifier. Verify the macOS adapter with VoiceOver. Track the
Windows handle prerequisite separately.
