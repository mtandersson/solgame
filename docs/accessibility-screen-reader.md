# Screen reader support: findings and plan (#183)

## Where we are
Solgame draws everything itself with Macroquad (Miniquad underneath). There is no
native widget tree, so platform screen readers (Orca/AT-SPI on Linux, VoiceOver on
macOS, Narrator/NVDA on Windows) see one opaque window. Keyboard play already works
for every game, which is the prerequisite for any screen reader story.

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

## Follow-up tickets
1. Announcer + status-bar text for focus and moves.
2. AccessKit spike (Linux/AT-SPI first, since Linux is the primary platform).
3. Model toolbar, piles and cards as accessible nodes.

Note: this is an assessment from the libraries' documented designs, not yet verified
against a prototype; the spike in step 2 should confirm Miniquad window-handle access.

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
`accesskit_windows` 0.35). Nothing was run against a screen reader: this container has
no AT-SPI session, so the Linux result below is from the APIs, not from Orca.

**What Miniquad gives us.** The only native-handle accessor in `miniquad::window` is
`apple_view()` (and `apple_view_ctrl()` on iOS), behind `target_vendor = "apple"`. There
is no public accessor for the X11 display/window, the Wayland surface or the Windows
`HWND`; the Linux backends load libX11/libwayland dynamically and keep them private.

| Platform | Adapter | What it needs | Verdict |
|---|---|---|---|
| Linux (AT-SPI) | `accesskit_unix::Adapter::new(activation, action, deactivation)` | No window handle. Optionally `set_root_window_bounds` (X11 only, for mouse review) and `update_window_focus_state` | **Go.** We can drive it from our own loop with the focus state we already track. Bounds can be skipped or approximated at first. |
| macOS | `accesskit_macos::SubclassingAdapter::new(view, ...)` | An `NSView*` | **Go.** `miniquad::window::apple_view()` returns it. |
| Windows | `accesskit_windows::SubclassingAdapter::new(hwnd, ...)` | An `HWND`, and construction before the window is first shown (it panics if visible) | **No-go as is.** Miniquad exposes no `HWND`, and our code only runs after the window exists. Needs a small Miniquad patch or fork that exposes the handle (and ideally a hook before show), or the bridge is skipped on Windows until then. |

**Recommended next steps.** (1) Behind an `accesskit` cargo feature, add a Linux adapter
with a window root node and one polite live-region node whose name is the latest
announcement text (`announcer`), updated only when the text changes; verify with Orca on
a real GNOME session. (2) Reuse the same tree builder on macOS through `apple_view()`.
(3) Open a separate ticket for the Windows handle. Modelling the toolbar, piles and
cards as nodes stays the later ticket. The feature must stay off by default and off the
hot path.

**Risks to check in the prototype:** the AT-SPI bridge runs its own thread and D-Bus
connection (it must not block the render loop and must degrade silently with no a11y
bus); a live region needs a stable node id and a text change to be announced, so
repeating the same sentence needs a counter in the node name; and macOS needs the
adapter created on the main thread before the first frame.

