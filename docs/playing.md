# Playing Solgame

[Back to the README](../README.md)

- [Controls and appearance](#controls-and-appearance)
- [Scores and past deals](#scores-and-past-deals)
- [Klondike and other games](#klondike-and-other-games)
- [Saving and continuing a deal](#saving-and-continuing-a-deal)
- [Demo](#demo) and [series](#series)
- [Back up, restore or move to another computer](#back-up-restore-or-move-to-another-computer)
- [Live status](#live-status), [sharing deals](#share-a-deal) and [copying the game state](#copy-the-game-state)
- [Options](#options)
- [Game rules at a glance](#game-rules-at-a-glance)
- [Accessibility controls](#accessibility-controls)

## Controls and appearance

Press **Alt** to focus the menus or use **Alt+G/E/V/O/H** for Game, Edit,
View, Options or Help. Use the arrows to navigate, Enter to choose and Esc
to return to the table. Hover over a toolbar button to see its shortcut.
View remembers the toolbar (**Ctrl+T**), status bar (**Ctrl+B**) and
fullscreen (**Ctrl+F**) settings. **Ctrl+I** opens About. **Ctrl+Q** exits.

Sound is off by default. In Options, **Ctrl+M** toggles sound and **Ctrl+L**
cycles the volume through 25%, 50%, 75% and 100%. Both settings persist
independently of reduced motion. Linux playback uses `aplay` from
`alsa-utils`, or `paplay` where that is missing. See [sound sources](../crates/solgame-app/assets/sounds/README.md).

**Options → Appearance → Theme** changes table, card fronts, card backs and window
style in one go. Eighteen themes are ready made, four of them for the seasons and
seven with English Pattern faces, the default among them. You can also keep four looks
of your own. Every theme has a light and a dark version.

The lists of tables and card backs also take a picture of your own: choose
**Your picture…**, pick an SVG, PNG, JPEG, WebP or BMP file, or drop one on the window (not on
Windows). An SVG stays sharp at every size. On the table a picture can fill, fit
whole or repeat as tiles, with a shade that keeps cards and words clear. Solgame
keeps its own copy beside its settings, so the original can move, and the copy is
part of a backup.

The list of card faces takes whole decks of your own: choose **Your cards…** and
pick a zip or a folder with one picture for each card, preferably SVG. The files
are named by rank and suit. All of these work, in capitals or not:

- `ace_of_spades.svg`, `spades_ace.svg`, `cardSpadesA.png`
- `AS.svg`, `10H.svg`, `TH.svg`, `spades-1.svg` (11, 12 and 13 are the courts)
- `spades/ace.svg`, with a folder for every suit

If a card has several files, the SVG is used, then the shortest name. Solgame
shows which cards are missing and uses its own for them. You can keep four decks,
remove them in the same list, and they are part of a backup.

Use **F2–F4** to switch the table, card fronts and card backs. **F7** toggles safe
autoplay; **F8** finishes a deal only when the visible board can be completed
without drawing from the stock or revealing hidden cards. **Q** moves the
selected card to its foundation, and **D** plays the stock.

## Scores and past deals

The win panel shows time, moves and the score recorded for that deal when available.

Most games award five points for each card brought home or removed from play.
The in-game rules explain which cards count.

- Spider and Spiderette start at 500 points. Each move costs one point and
  each completed run earns 100.
- Golf counts the cards left in the columns. A lower score is better.
- Pyramid awards five points per card cleared from the pyramid.
- Memory games award five points per card found and deduct one for each
  unsuccessful pair of flips. The score cannot fall below zero.
- Games scored by hands add up the values of the hands.
- Klondike uses five points per card brought home unless you choose Standard
  or Vegas under Score in Options. Vegas also shows the running total over
  all your finished Vegas deals. Resetting Klondike statistics clears it.

Pass `--reduced-motion` to skip win animations, or press Escape during a celebration.

Press **L**, or choose **Past deals** in the View menu, for your past deals stored locally: wins, losses and abandoned deals, newest start first, with the local date and time each was started and a result column; **F** (or the Show button) filters by result and **G** limits the list to the game on the board. Replaying a deal
starts a separate attempt; undoing and winning again keeps the first result.
Replacing a deal after at least one move without winning records it once as **abandoned** (its own category, not a loss); quitting the app does not. The statistics (**F5**) show played, won, abandoned, current and best win streak, and quickest win per game; abandoning resets the streak. Click a column title, or press **←** and **→**, to sort by it; **Space** turns the order round. **F** limits the table to games that you have played, won or not yet won, **S** counts only this session, and **C** shows charts of wins per day, week or month and of how deals ended, for all games or the selected one.

Press **Tab** in past deals or **Enter** in the summary to open the
**high scores** for the selected game. Each row shows the score, deal number,
date, time and moves. Select a row to replay that deal. Ties are broken by
fewer moves, then time. Spider, Spiderette and Klondike Standard require a
win. Vegas scores do not qualify. Other games count unfinished deals too.

The **overall score** adds up your best score in each built-in game. Golf
contributes five points per card cleared. The total excludes Vegas and games
with your own rules. Deals played before a game had scoring are not listed.

## Klondike and other games

Klondike starts in manual mode. F7 or the Auto button toggles safe foundation transfers, one card at a time; it never draws or guesses tableau moves. Esc stops it. Undo stops it and restores one move. Q sends the selected or focused card to its matching foundation when legal. D plays the stock manually.

Press **F6** twice to start a new deal using the other rule profile. Draw One and
Draw Three records use the same local history format and are labeled separately.

**Thoughtful** opens all 28 Klondike tableau cards from the start. It uses
Draw Three and unlimited stock recycling, with separate save and history identity.
Choose it from **F10**; the Klondike **F6** draw-mode change is not offered there.

**Whitehead**, also in **F10**, opens the tableau but builds down in matching
colours. Only same-suit sequences can travel together. Any card or movable
sequence can fill a vacancy, and the stock is drawn one at a time with no
redeal. It has its own local save and history identity.

**Easthaven**, in **F10**, starts with three cards per column. Build down in
alternating colours. Only Kings or King-led runs can move into empty columns.
Click the stock or press **D** to deal onto the tableau, including empty
columns; the last deal adds only three cards. Easthaven has no waste pile
or redeal and keeps its own save and history identity.

**Yukon**, in **F10**, has no stock or waste. A face-up card can carry every
card lying on it, even when they are out of order. Only the lead card must
fit: one lower and the opposite colour, or a King in an empty column.
Yukon keeps its own save and history identity. **Russian Solitaire** shares
that setup and group movement, but a group must land on the next higher
card of the same suit. It has separate saves and records from Yukon.

In **FreeCell**, **Q** sends the selected or focused exposed card to its
foundation if legal. **F7** or **Auto** moves safe cards to foundations one at
a time. Other input, including Escape and Undo, stops Auto. FreeCell does
not offer **Finish**. **Baker’s Game** shares the FreeCell controls and
spare-space limits, but tableau cards and moved groups build down in one suit.
It keeps its own saves and records. A random deal is not guaranteed to be solvable.

**Eight Off** has eight single-card cells, with the first four filled at the
start. Move one card at a time, build down in the same suit, and use only
Kings to refill empty columns. Select it from **F10**; the keyboard and mouse
reach all eight cells.

In Klondike, F9 deals FreeCell (repeat F9 to confirm, or press Escape to
keep the current deal); in other games it opens the game library. In Spider, click the stock or
focus it and press Enter to deal a row. Spider collects completed runs automatically and keeps separate statistics for one, two and four suits.

## Saving and continuing a deal

Automatic saving is on by default. Change it in **Options** or press
**Ctrl+S**. Closing the window or choosing Exit saves an unfinished deal
with at least one move. Startup continues only the last unfinished deal and
restores its elapsed time and undo history. If automatic saving is off or
there is no eligible last checkpoint, Select Game opens. Escape goes back
to the start screen, where F10 reopens the chooser and Ctrl+Q quits. Its menus
and toolbar already offer all that needs no game on the table, such as
statistics, past deals, options and the daily patience. Passing
`--seed` starts the requested deal instead. Unreadable saves are preserved
and reported.

Switching games through **F10** saves the current deal in its own local
slot under `solgame/saves/`. The catalog marks saved games. Choose
**Continue saved deal** (Enter) to move the save back onto the table or
**New deal** (N) to replace it. Starting a new deal or winning clears that
game's automatic slot. A past or daily deal that would replace another saved
deal of its game asks first: choose it again to go on. If a deal of that game is already on the table, the two change
places. Each game has one slot, so leaving the game keeps only the deal on the table. Closing and saving a game does not count as abandoning it.

**F11** and **F12** still save and restore one separate manual checkpoint.
Repeat the command to confirm or press Escape to cancel.

Press **F10** for the game catalog. Type to filter variants, then use the arrow
keys and Enter to choose one. Favorite markers are saved locally. Opening the
catalog does not replace your deal; choosing another game requires confirmation,
unless the deal on the table is won.

The list on the left sorts the games into groups, with a selection **For
beginners** near the top. **Decks**, **Difficulty** and the play status narrow
down whatever group and search is chosen. Tab moves between them, the arrow keys
change them, and the pager or mouse wheel shows more groups in a small window.
The library remembers the group, the filters and the order between games and
after a restart, but not the search. **Show all** (F9) clears the
group, the filters and the search.

Press **F8** in the catalog to save your own rules for the selected game: how
many cards the stock turns, how often it may be dealt again, what an empty
column takes, how columns build and how many cards move together. Many games
also take another number of columns, free cells and decks. They get a name, a place next to the original game, and saves and
statistics of their own. F8 on your own rules changes or deletes them; finished
games stay in the history. Games without these settings do not offer them.

**Game > Make your own game** (W) opens the same dialog for a new game: choose
what to start from, such as Klondike, FreeCell or Spider, and then each rule in
turn. **Copy rules** (Ctrl+C) puts the rules on the clipboard as text, and
**Paste rules** (Ctrl+V) takes over rules that another player sent you.

On a fresh deal or replay, cards glide individually into place, including the
initial waste card in Golf. A click during the brief animation
settles the board without selecting or dragging a card; click again to play.
Keyboard shortcuts work immediately. Resuming a checkpoint shows the saved
board directly. Moves and undo glide cards to their new places in Klondike and FreeCell (one shared queue; the board is always already final, so input never waits). Turn on **Reduced motion** in the Appearance panel (**A**, then **J**) or pass `--reduced-motion` to skip glides, deal and win animations. The panel choice is saved.

In Spider, a legal stock row deals its ten cards individually. If dealing
the row completes a run, the board settles immediately instead of showing
cards that the run already removed.

In Klondike, a brief outline confirms a card reaching a foundation, including
manual placements and moves made by Quick Move, Autoplay, or Finish. The
outline does not move cards or affect clicks, and is off with `--reduced-motion`.

**F5** opens local statistics with the current game selected. Use the wheel,
arrow keys or Page Up and Page Down to browse. **Tab** cycles through **Past deals**, **High scores**
and the summary. Past deals show the local date and time each attempt started.
Select a deal and press Enter twice to confirm replay.
Win percentage includes wins, losses and abandoned attempts.

Reset selected or all games by clicking the same reset button twice. Esc
cancels the request. Solgame keeps the original records in a unique
`reset-backup-*` directory under the native history folder. Backups remain
available after later writes and are excluded from statistics.

## Demo

**Help > Demo of this game** (E) plays the current game by itself on a separate
deal. A caption names the rule behind each move. Space pauses, the right arrow
takes one step, S changes the speed, N deals again and Esc stops. Solgame looks
ahead for a deal and moves that show the game well; if it finds no win, the
demo ends where it got stuck and says so. Your own deal, clock, statistics and
saves are not touched.

## Series

**Game > Series** (Ctrl+.) plays up to ten games in a row with one combined
result. Pick the games in the library, or press F6 to draw them from the games
the library shows with your search and filters. A series keeps its name, its
place and its results when you close Solgame, and can be played again with the
same or new deals. A game you skip or give up is shown as such and never counts
as a win. Every game also counts in the normal statistics.

## Back up, restore or move to another computer

**Game > Back up and restore** (Ctrl+,) saves statistics, settings, favourites,
notes, own rules and unfinished deals to one `.solgame` file in your downloads
folder. The same dialog lists the backups there and imports one; you can also
drop a file on the window, except on Windows. It works in both directions between the desktop and
the browser version.

An import first shows what the file holds. Solgame then restarts and adds it:
settings are replaced, and favourites, own rules and statistics are added
together without counting a deal twice. Where both have a note or different
unfinished deals of a game, the ones already here stay. A damaged file, or one
from a newer Solgame, changes nothing. The settings from before the last import
stay in the list.

## Live status

The status bar counts moves on the current line of play, just like history and saves. Undo subtracts a move and Redo restores it. Cards left excludes completed foundations and Spider runs. Golf and Pyramid show the remaining stock instead.

Timing starts on the first move and pauses at the starting position, when the window loses focus, in dialogs, and when no legal move remains. The first win freezes the recorded time. Turn off **Show elapsed time** in Appearance to hide the clock while keeping timing in saves and history.

Press **P** or use **Game → Pause** to stop the clock and Auto yourself. The table
is blurred until you press P, Enter or Space, so a pause does not help you study the
deal.

## Share a deal

Use **Ctrl+G** or **Game → Select deal** to enter a decimal number from
0 through 18446744073709551615. Enter starts the deal after confirmation,
Esc cancels, and F2 picks a random deal, as New does. **Ctrl+C** or
**Game → Copy deal** copies the game title and number to the clipboard.

## Copy the game state

Click the game and deal at the bottom left, or use **Ctrl+O** or
**Game → Copy game state**, to copy the whole position as text for a bug report
or a chat. It lists the version, deal, moves, time, main options and every
pile. Cards in square brackets are face down, so the text reveals them. The last
line replays the moves: it is a save file in base64. A won deal has no replay line.

If the desktop game cannot confirm that the text is on the clipboard, for either copy
command, it says so and saves the text to `copied.txt` in its settings folder.

## Options

Open Options with **A**. It has four pages: **Appearance**,
**Game**, **Mouse** and **Accessibility**. A moving picture at the bottom shows what the
choice under the pointer or in focus does. Ctrl+Tab changes the page, Tab and
Shift+Tab move between controls, Left and Right change a setting, and Space or
Enter activates the focused control. OK saves the preview. Esc or Cancel restores
the previous settings. Restore defaults resets all pages, also as a preview until
you accept it.

**Theme** sets the table, card faces, card backs and window style in one go.
**Window style** is only the look of menus, windows and buttons.

On the **Mouse** page you choose what a right-click and a double-click on a card do.
Each can send the card to its foundation and to another column. If both are on, the
foundation comes first. All of them start on, in every game, and so does **Move with
one click**, which moves a card at once if it fits in only one place.

**Light or dark** chooses the version of the window style and the table.
*System* follows the setting of the desktop or the browser, also while Solgame
is open, and is light when there is no answer. On Linux the answer comes from
the desktop's settings portal. High contrast wins over both versions.

The draw default applies on startup and to the next new classic Klondike
deal. The catalog preselects it when opened from classic Klondike. Selecting
a specific catalog entry or replaying a deal keeps that deal's rules.

Hold a mouse button still on a pile to light up the open cards that fit there:
solid yellow for those that can go now, dashed blue for those still covered.
On a card in a cell, or one with other cards on it in a column, the places where
that card can go light up instead.
Nothing moves when a long right press is released.

**Play safe cards for me** enables safe autoplay for the Klondike
and FreeCell families. F7 overrides it for the session. Undo pauses it.
Spider automatically collects completed runs. **Show where a card fits**
marks valid destinations while dragging. In Golf and TriPeaks a click plays a
card at once, and it can also be dragged to its pile. Turning off abandonment
confirmation skips the replacement prompt, while overwriting a manual save
still asks.

## Game rules at a glance

### Copper Gate

In the game picker search for **Copper Gate**. Build descending runs of alternating colours across ten columns. Move a whole ordered run or any suffix. Only a King can lead into an empty column. Draw one card at a time without recycling and build eight foundations by suit from Ace to King.

### Silk Road

Build down in suit. Move ordered runs. Any card can lead into a space. Draw 1 at a time from 64 cards. No redeals.
Build eight suited foundations from Ace up to King.

### Switchback

Build up or down by alternating colour. Move single cards. Any card can lead into a space. Draw 1 at a time from 64 cards. No redeals.
Build eight suited foundations from Ace up to King.

### Moon Ladder

Build up by matching colour. Move ordered runs. Aces lead into spaces. Draw 2 at a time from 64 cards. One redeal.
Build eight suited foundations from King down to Ace.

### Painted Steps

Build down by matching colour. Move ordered runs. Any card can lead into a space. Draw 3 at a time from 61 cards. Two redeals.
Build eight suited foundations from Ace up to King.

### Tidal Ring

Build down (King on Ace allowed) regardless of suit. Move ordered runs. Kings lead into spaces. Draw 1 at a time from 54 cards. No redeals.
Build eight suited foundations from Ace up to King.

### High Meadow

Build up regardless of suit. Move single cards. Any card can lead into a space. Draw 1 at a time from 59 cards. One redeal.
Build eight suited foundations from King down to Ace.

### Harbor Lights

Build up or down in suit. Move ordered runs. Any card can lead into a space. Draw 2 at a time from 64 cards. Two redeals.
Build eight suited foundations from Ace up to King.

### Snow Bridge

Build down by alternating colour. Move ordered runs. Empty columns stay closed. Draw 1 at a time from 69 cards. Two redeals.
Build eight suited foundations from Ace up to King.

### Mirror Hall

Build up by alternating colour. Move ordered runs. Aces lead into spaces. Draw 3 at a time from 52 cards. One redeal.
Build eight suited foundations from King down to Ace.

### Pocket Parade

Build down in suit. Move single cards. Any card can lead into a space. Draw 1 at a time from 22 cards. No redeals.
Holding cells: 2. Build four suited foundations from Ace up to King.

### Kingfisher

Build up in suit. Move ordered runs. Aces lead into spaces. Draw 1 at a time from 28 cards. One redeal.
Holding cells: 1. Build four suited foundations from King down to Ace.

### Glass Arcade

Build up or down by matching colour. Move single cards. Empty columns stay closed. Draw 2 at a time from 22 cards. One redeal.
Holding cells: 4. Build four suited foundations from Ace up to King.

### Lantern Walk

Build down (King on Ace allowed) by alternating colour. Move ordered runs. Any card can lead into a space. Draw 3 at a time from 22 cards. One redeal.
Holding cells: 1. Build four suited foundations from Ace up to King.

### Three Keys

Build down regardless of suit. Move single cards. Kings lead into spaces. Draw 1 at a time from 19 cards. No redeals.
Holding cells: 3. Build four suited foundations from Ace up to King.

### Silver Spire

Build down (King on Ace allowed) in suit. Move single cards. Any card can lead into a space. Draw 1 at a time from 22 cards. Two redeals.
Holding cells: 2. Build four suited foundations from Ace up to King.

### Crown Relay

Build up or down regardless of suit. Move ordered runs. Aces lead into spaces. Draw 3 at a time from 17 cards. No redeals.
Holding cells: 2. Build four suited foundations from King down to Ace.

### Redwood Trail

Build down by matching colour. Move single cards. Empty columns stay closed. Draw 2 at a time from 24 cards. Two redeals.
Holding cells: 3. Build four suited foundations from Ace up to King.

### North Wind

Build up by alternating colour. Move single cards. Any card can lead into a space. Draw 2 at a time from 21 cards. One redeal.
Holding cells: 4. Build four suited foundations from King down to Ace.

### Amber Lock

Build down (King on Ace allowed) by matching colour. Move ordered runs. Kings lead into spaces. Draw 1 at a time from 27 cards. One redeal.
Holding cells: 1. Build four suited foundations from Ace up to King.

### Rainfall

Build down by alternating colour. Move ordered runs. Any card can lead into a space. Deal 32 stock cards in rows of ten, left to right. Gaps allowed.
Holding cells: 2. Build four suited foundations from Ace up to King.

### Sunrise Ridge

Build up in suit. Move ordered runs. Any card can lead into a space. Deal 22 stock cards in rows of ten, left to right. Fill gaps before dealing.
Holding cells: 3. Build four suited foundations from King down to Ace.

### Crosscurrent

Build up or down by alternating colour. Move ordered runs. Any card can lead into a space. Deal 28 stock cards in rows of ten, left to right. Gaps allowed.
Holding cells: 1. Build four suited foundations from Ace up to King.

### Stone Orchard

Build down by matching colour. Move ordered runs. Kings lead into spaces. Deal 22 stock cards in rows of ten, left to right. Gaps allowed.
Holding cells: 4. Build four suited foundations from Ace up to King.

### Kings Ferry

Build up regardless of suit. Move ordered runs. Aces lead into spaces. Deal 29 stock cards in rows of ten, left to right. Gaps allowed.
Holding cells: 2. Build four suited foundations from King down to Ace.

### Spiral Court

Build down (King on Ace allowed) in suit. Move ordered runs. Any card can lead into a space. Deal 28 stock cards in rows of ten, left to right. Fill gaps before dealing.
Holding cells: 3. Build four suited foundations from Ace up to King.

### Slate Quarry

Build down in suit. Move single cards. Empty columns stay closed. Deal 16 stock cards in rows of ten, left to right. Gaps allowed.
Holding cells: 4. Build four suited foundations from Ace up to King.

### River Junction

Build up or down regardless of suit. Move single cards. Any card can lead into a space. Deal 34 stock cards in rows of ten, left to right. Fill gaps before dealing.
Holding cells: 1. Build four suited foundations from King down to Ace.

### Dawn Chorus

Build up by matching colour. Move single cards. Any card can lead into a space. Deal 27 stock cards in rows of ten, left to right. Gaps allowed.
Holding cells: 3. Build four suited foundations from King down to Ace.

### Autumn Loop

Build down (King on Ace allowed) by alternating colour. Move single cards. Any card can lead into a space. Deal 14 stock cards in rows of ten, left to right. Fill gaps before dealing.
Holding cells: 2. Build four suited foundations from Ace up to King.

### Spring Well

Build down by alternating colour. Move ordered runs. Any card can lead into a space. Waste fills gaps automatically. Draw 1 at a time from 27 cards. No redeals.
Holding cells: 2. Build four suited foundations from Ace up to King.

### Royal Fountain

Build up by matching colour. Move ordered runs. Aces lead into spaces. Waste fills gaps automatically. Draw 3 at a time from 23 cards. One redeal.
Holding cells: 3. Build four suited foundations from King down to Ace.

### Archipelago

Build up or down in suit. Move single cards. Any card can lead into a space. Waste fills gaps automatically. Draw 2 at a time from 22 cards. Two redeals.
Holding cells: 4. Build four suited foundations from Ace up to King.

### Echo Chamber

Build down (King on Ace allowed) by matching colour. Move single cards. Kings lead into spaces. Waste fills gaps automatically. Draw 1 at a time from 22 cards. No redeals.
Holding cells: 1. Build four suited foundations from Ace up to King.

### Garden Maze

Build up or down regardless of suit. Move ordered runs. Empty columns stay closed. Waste fills gaps automatically. Draw 3 at a time from 30 cards. No redeals.
Holding cells: 2. Build four suited foundations from King down to Ace.

### Hidden Brook

Build down in suit. Move ordered runs. Any card can lead into a space. Stock fills gaps automatically. Draw 1 at a time from 25 cards. No redeals.
Holding cells: 2. Build four suited foundations from Ace up to King.

### Sun Vault

Build up by alternating colour. Move ordered runs. Aces lead into spaces. Stock fills gaps automatically. Draw 2 at a time from 27 cards. One redeal.
Holding cells: 1. Build four suited foundations from King down to Ace.

### Twin Falls

Build up or down by matching colour. Move ordered runs. Any card can lead into a space. Stock fills gaps automatically. Draw 3 at a time from 25 cards. One redeal.
Holding cells: 2. Build four suited foundations from Ace up to King.

### Turning Mill

Build down (King on Ace allowed) regardless of suit. Move single cards. Empty columns stay closed. Stock fills gaps automatically. Draw 1 at a time from 23 cards. Two redeals.
Holding cells: 4. Build four suited foundations from Ace up to King.

### Evening Star

Build up in suit. Move single cards. Any card can lead into a space. Stock fills gaps automatically. Draw 2 at a time from 27 cards. No redeals.
Holding cells: 3. Build four suited foundations from King down to Ace.

## Accessibility controls

Use **View** to toggle high contrast (**Ctrl+K**) or zoom from 100% to
200% in 25% steps (**Ctrl+=**, **Ctrl+-**, **Ctrl+0** to reset). Pan with
**Ctrl+arrow keys** or drag with the middle mouse button. The camera scales
cards and controls together. Zoom and contrast persist between launches.
**Zoom per game** (**0**) lets every game remember its own zoom; reset then
affects only the game on the table.

**Options > Win animation** (**I**) chooses what the cards do after a win and shows
it: falling, fountain, wheel, wave, or a random one. A click or a key skips it.

**Options > Show hidden cards** lets you hold **S** to see every face-down card on
the table, and the next card of the stock. Such a deal is listed as *Helped* in
Statistics. It does not count towards wins, streaks, records or the daily
patience, and neither does playing the same deal again.

**Options > Game > Say when the deal is over**, set to **Can't be won**, tells you when
a deal can no longer be won. It knows only the cards you have seen and which ones must still be hidden,
never where they are, and speaks up only if no order of them could be won. So it can
miss a lost deal, above all early in a deal with many hidden cards. Undo may still
save the deal. A win counts as usual; Statistics shows that the warning was on.

In **Appearance**, choose four-colour suits for green clubs and blue
diamonds. Illustrated decks keep the original court art and show the suit
colour in both corner indices. Keyboard focus is dashed, selection has a
solid inset border, and available drop positions have corner brackets.
See the [screen reader assessment](accessibility-screen-reader.md).
