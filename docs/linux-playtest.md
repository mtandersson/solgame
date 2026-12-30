# Native Linux playtest

Run this from the checkout root in a terminal on a graphical Linux desktop.
Use the repo's [direnv setup](development.md#run-locally), or enter the same shell
with `nix develop --no-write-lock-file` if you do not use direnv.

## 1. Build and launch with disposable app data

In the same terminal:

```sh
cargo build --locked -p solgame-app
cargo test --locked -p solgame-app --test klondike_table a_known_deal_is_won_with_the_keyboard_alone

solgame_smoke="$(mktemp -d /tmp/solgame-smoke.XXXXXXXX)" &&
  mkdir -p -- "$solgame_smoke/config" "$solgame_smoke/data" &&
  printf 'Isolated test data: %s\n' "$solgame_smoke" &&
  env XDG_CONFIG_HOME="$solgame_smoke/config" XDG_DATA_HOME="$solgame_smoke/data" \
    cargo run --locked -p solgame-app -- --seed 5
```

If either directory command fails, do not launch. Keep that terminal open: the
second launch below uses the same temporary directory. On Linux, Solgame reads
absolute `XDG_CONFIG_HOME` for appearance and catalog favorites and absolute
`XDG_DATA_HOME` for the one-slot checkpoint and local win history. Those
overrides apply only to the launched process and do not touch your default
Solgame files. Do not copy test files back into your real profile.

Check that the test reports **1 passed**. It replays the seeded deal through
the keyboard controls of the shared table. The steps below cover the window
and native input.

### Finish a known draw-one deal

For a repeatable mouse or keyboard playthrough, leave automatic foundation
moves off and follow the [seed 5 replay](../crates/solgame-core/tests/fixtures/seed-5.replay).
Read each token as one action. A standalone `D` draws or recycles the stock.
In a transfer, `W` means waste, numbers are columns from the left, and
`C`, `D`, `H`, `S` are the four foundations by suit. Count rows from the
top, including face-down cards. For example, `7.6>2` moves the run starting
at the sixth card in column seven onto column two.

1. For `3>H`, right-click the exposed ace in column three or focus it with
   Tab and press **Q**. Undo with **U** and try the other input method.
2. Continue with `4>H`. For tableau moves, click the source then the target,
   or use Tab and the arrow keys to focus each and Enter to select it.
3. After all 127 actions, check the win dialog for deal 5. Close it and
   undo the last transfer. Press **F8** to finish again and check that
   the same attempt appears only once in Statistics.
4. Replay the deal and enable **F7** separately. Verify that safe foundation
   moves run automatically and that switching it off stops the sequence.

The checkout includes [card artwork credits](../crates/solgame-app/assets/cards/README.md)
and [font sources and licence terms](../crates/solgame-app/assets/fonts/README.md).

## 2. Sample the catalog

Open **Games (F10)**; starting a game takes confirmation. Check that Escape
before confirmation keeps the current board. Then try each entry:

| Game | Find one action to verify |
| --- | --- |
| Klondike · Draw 1 | On the initial seed 5, use D once: one card enters the waste. |
| Klondike · Draw 3 | Press D: up to three cards fan out; only the top card can be played. |
| FreeCell | Move an exposed column card to a free cell using click or Tab/Enter. |
| Spider · One Suit | Click the stock, or focus it and press Enter; one row deals onto all ten columns when legal. |
| Pyramid | Use D to draw; select two exposed cards totaling 13, or remove an exposed King by itself. A covered card must not select. |

In each game check **U** restores the last action. **R** twice should replay
the same seed and game; **N** twice should start a new seed without changing
the game. Try one transfer or selection with the mouse and with Tab/Enter.

## 3. Check save, appearance and display

At 100%, 150% and 200% desktop scaling, resize the window during a deal.
Check that card corners remain legible, keyboard focus stays visible and
clicks select the card under the pointer. Repeat with reduced motion enabled.

- **Checkpoint:** In an unfinished game with at least one move, press **F11**
  twice to save. Note the variant, seed and visible board. Change a card or
  start another deal; **F12** twice should restore the saved variant, seed and
  board. **U** should still undo a move from before the save. Repeat with
  Pyramid to check its separate move format. Escape should cancel either prompt.
- **History (F5):** Confirm fresh test history is empty. If you finish a
  deal, the win should appear once, even after undoing and winning again.
  Replaying starts a new attempt. If you do not finish a deal, mark the win
  path as not exercised rather than inferring success.
- **Shortcuts (F1) and Appearance (A):** Open with keyboard and mouse; close
  with Escape and Close. Check displayed shortcuts match the selected game.
  Theme, Table, Card faces and Card backs each open a list with a preview.
  Keep a mixed look as a theme of your own, use it and remove it.
  Change each of them with the mouse or Tab/Enter; F2/F3/F4 should
  still work. Restart with the same isolated directories and confirm
  appearance choices persist.
- **Motion:** During an animated deal, click once on the board to settle it;
  the click must not play a card. Click again to play. After closing the app,
  launch again with the same test data, explicitly disabling motion:

  ```sh
  test -n "${solgame_smoke:-}" &&
    test -d "$solgame_smoke/config" &&
    test -d "$solgame_smoke/data" &&
    env XDG_CONFIG_HOME="$solgame_smoke/config" XDG_DATA_HOME="$solgame_smoke/data" \
      cargo run --locked -p solgame-app -- --seed 5 --reduced-motion
  ```

  Check the first click acts without waiting for a deal animation. If you
  reach a win, check that reduced motion does not run the celebration.
- **Narrow window / HiDPI:** Resize to roughly 800×550 or smaller if usable,
  then test again at the desktop's usual high-DPI scale if available. Check
  that an edge-column card, stock, header buttons and modal Close targets
  agree with their visible bounds and that text remains readable.

Record the commit, distro, desktop session and scale, what passed, what was
not exercised, and the variant, seed and steps for any issue. Leave the disposable
directory in place if its contents are needed to reproduce a fault.

## Right-click destinations

Open Options with A and go to the Mouse page. **Klondike and FreeCell** under
"Right-click a card to send it" is the original shortcut. **All games** (default) adds the
other games and **Never** turns it off.
Tableau moves have their own setting and start on. Q still uses keyboard focus or selection.

Run `solgame --seed 36` and right-click the exposed heart ace in column six.
With default settings it goes to the foundation.
Undo, enable only the tableau option, and repeat. The ace goes to column two
on the spade two. This priority preserves the existing foundation shortcut.
For a run, click its first exposed band. The first legal tableau column wins.
With both options off, the board and undo history should stay unchanged.

A right press held longer than a click plays nothing. It lights up the open cards
that fit on the pile, until the button is released. On a card inside a column it
lights up the places where that card can go.

## Double-click destinations

Repeat the seed 36 test with two left clicks and the separate Double-click
settings. Turn off “Move with one click” first. The first choice again means foundation moves in games like Klondike and FreeCell.
With both destinations enabled, as from the start, the foundation wins, then the first
legal column if the card cannot go home. Click the same exposed card twice
within 350 ms. Moving to a neighboring card or starting a drag must never
launch a shortcut. Single clicks then only select cards and operate stock.

## Compare real windows with headless replays

On Linux, run this from the checkout root. The development shell includes
Xvfb and xdotool. No desktop session or existing save is needed.

```sh
nix develop -c cargo test --locked -p solgame-app --test gui_e2e_families -- --ignored --test-threads=1
```

To run one case, add its test name before the final `--`. Each test starts
a private display and the built game, loads a seeded checkpoint with F12,
sends keyboard or mouse input and saves with F11. The comparison checks the
deal, move count, outcome and every zone including hidden cards and facing.
The fixtures cover short sequences, not entire wins.

| Test | Window input |
| --- | --- |
| freecell | Seed 5, drag column four to one, click into a free cell and right-click to the foundation |
| spider | Seed 1, first five transfers from the one-suit fixture and an immediate stock click |
| pyramid | Seed 5, click stock and press D |
| golf | Seed 0, click column six and press D |
| forty_thieves | Seed 33, drag a legal tableau card and press D on the shared board |
| klondike_double_click | Seed 36, double-click the heart ace |

A failure prints the game, seed and temporary profile path. Compare the saved
actions with the expected replay and file a separate issue for any divergence.

## Rules and shortcuts in Help

The `whitehead_help_preserves_deal` window test draws a card, opens Help,
clicks over the stock, scrolls and switches tabs. It closes the dialog with
Escape and F1 in separate visits. The final draw and save must match exactly
two draws in the headless game.

| Whitehead | Before | After |
| --- | --- | --- |
| 800 × 570 | [Original](help/whitehead-800-before.png) | [Diagram above Layout](help/whitehead-800-after.png) |
| 1280 × 850 | [Original](help/whitehead-1280-before.png) | [Diagram beside Layout](help/whitehead-1280-after.png) |

Compare [FreeCell with cells](help/freecell-800-after.png) and
[Pyramid at 2000 × 1370](help/pyramid-2000-after.png). Press End on the Rules
tab to read the board guide in text. Home returns to the objective.

## Inspect a partly covered card

In Whitehead, hold Ctrl and right-click the visible strip of a covered
face-up card. The enlarged card stays up while the button is down and for
at least 1.2 seconds unless dismissed. A click or Escape closes it. Elsewhere Ctrl+right-click opens the play-area menu. Plain
right-click and double-click retain their configured quick moves.

Press V to inspect by keyboard. Use the arrow keys to browse overlapping
faces and Escape or V to return. Try the same in Pyramid and on a Draw Three
waste fan. A back, a fully obscured card and an uncovered top card must never
appear in the inspection list. The `peek_keeps_the_selected_freecell_card`
window test checks that dismissal consumes the click and preserves a selection.

## Klondike practice

Make a move, then open Help → Klondike practice (B). Check that the arrow
matches each explanation. Space plays or pauses and Right takes one step
and pauses. At the end, replay with Space or stop with Esc. Check that the
original game, move count, clock and undo history resume where you left off
and no practice result appears in statistics. Press N after leaving to start
a normal deal through the usual confirmation.

During practice, press R or click Reveal cards. Verify that playback
pauses, face-down cards appear in gold and each pile starts with its top card.
Right and Space should leave the overview unchanged. R or Esc returns to
the same step with cards hidden. Switching windows also hides the overview.

## Card transfers

Open Look (A). Under Card transfers choose Both (default), Drag only, or
Click only. In FreeCell, confirm that only the chosen gestures move cards.
Click only also accepts taps. Stock actions and games with mandatory clicks
(such as Pyramid) stay available. Check keyboard selection and Undo in each
mode. Save and reopen to verify that the settings persist.

On the Mouse page of Options, keep “Move with one click” on (default) with “Drag or click” or “Only click”.
In Klondike Draw One seed 5, tap the ace of hearts in column 3 once.
It should move home. Double-clicking it on a fresh deal should also make
just one move. In FreeCell seed 5, tap column 4. With multiple cells
available the card stays selected until you choose a destination.
