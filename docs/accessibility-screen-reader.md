# Screen reader support (#183, #1037)

## Getting started

On Linux start Orca, or on macOS enable VoiceOver. From the repository root
run the following command (inside `nix develop` on Linux).

```sh
cargo run --locked --bin solgame
```

The feature `screen-reader` is on by default. The original `accesskit` flag
remains an alias. For a disposable Klondike Draw 1 deal append `-- --seed 5`.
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
announced. The native Windows build has no screen reader bridge.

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

## How announcements reach the player

`announcer.rs` builds descriptions from the rules engine's events and the
current focus. The graphical table supplies those descriptions to the active
platform bridge. Linux uses `accesskit_unix::Adapter` in
`screen_reader/linux.rs` to publish both the status region and the items in
the window. The macOS and browser paths deliver announcements as described
above.

## Windows

The Windows AccessKit subclassing adapter needs a window handle before the
window is shown. Miniquad 0.4.11 does not expose that handle to Solgame.
See [the original adapter investigation](https://github.com/mtandersson/solgame/issues/462).
