# Adding a patience with existing mechanics

Every game has its own file under `crates/solgame-core/src/games`, in the
folder of the games it shares rules with. The file holds the game's name, rule
factory and `DEFINITION`; `use crate::games::prelude::*;` brings in what it
needs. Recipes shared by several games are next to it, often in `builders.rs`.
Append the new `DEFINITION` to `DEFINITIONS` in
`crates/solgame-core/src/engine/registry.rs`. The catalog derives its size and
the desktop discovers non-native games automatically.

For optional further reading, compare the deal and moves with the
[Wikipedia criteria](wikipedia-links.md). Add a matching article under the
stable ID in the sorted [link table](../crates/solgame-app/src/wikipedia.rs).

1. Choose a stable lowercase ID using letters, numbers and hyphens. Keep it
   unique across engine IDs, favorite keys, history keys and historical aliases.
   Write the ID and title once, in the file's `BuiltinIdentity`, and use that
   everywhere else. The registry refuses a factory that disagrees with it.
2. In the factory, reuse an existing spec: take a copy with
   `Arc::unwrap_or_clone`, call `spec.rename(IDENTITY)`, change what differs and
   end with `spec.finish()`, which checks it. For a table of its own, write
   `GameSpec { zones, deal, rules, ..GameSpec::named(IDENTITY) }` and name only
   the fields that differ from one deck, no stock and all cards on the
   foundations. `ZoneSpec::columns(7)`, `ZoneSpec::stock((0, 0))`,
   `DealStep::REST` and `Link::DOWN_ALTERNATING`, `DOWN_IN_SUIT`, `UP_IN_SUIT`
   and `ANY` cover the common parts. So do `ZoneSpec::row`, `DealStep::one_each`,
   `DealStep::open`, `MoveRule::single`, `Link::step`, `StockPolicy::new`,
   `DealRowRule::to` and `RefillRule::one`. The prelude also brings in the pile
   roles, so write `Tableau`, not `ZoneRole::Tableau`. Keep released rule and shuffle revisions
   stable.
3. Supply the catalog name, family, rules, difficulty and tags. Choose
   `DesktopProfile::DEFAULT` for standard ten-column boards, or name a layout with
   `DesktopProfile::columns` or `DesktopProfile::grid`. Left and Right stop at every
   pile; add `.exposed_cards()` to the definition to stop at every open card. For example, `Strip::SevenWaste` gives
   seven columns plus stock and waste. `Grid::Fans(6)` puts six fans in
   each row. `Grid::Large` fits any three- or four-deck table: the app
   derives the rows and card sizes from the piles. Pair games can use `Activation::Pair` and
   `FocusPolicy::PairParticipants`. Pixel geometry lives in the app.
   If players know exactly this game by other names, add
   `.also_called(&[...])` to the definition; the library search finds them.
   The family is the group in the Game Library: choose the one where a player
   would look for the game, and keep `Other` for games that fit nowhere.
   In the help, write the summary, the layout and the tip by hand and end with
   `..RuleText::FROM_SPEC`. The aim, the stock and the moves are then written
   from the rules by `engine/rule_text.rs`, in the same order for every game,
   and also follow the player's own rules. Write one of them by hand only when
   the rules cannot say it well. The registry refuses a game with a rule that
   has no sentence: add the sentence there if other games can use it.
4. Run the tests below. Open the picker, play the new game and check the
   help text and layout. If a new mechanic is needed, add a dedicated
   seeded fixture testing its legal moves, end condition and replay.

For a three- or four-deck version of a game, start from `enlarge` in
`crates/solgame-core/src/games/large.rs`. It keeps the rules and replaces the
homes and columns; the new file then sets the deal and what differs. Add the
game to `crates/solgame-core/tests/large_games.rs`.

Write the rules of a game with columns as a line or two in
`crates/solgame-core/tests/older_games.rs`, and those of a game that removes pairs
or groups in `pairing_relatives.rs`. Both compare every move the board offers with
the written rules. An app test is only for something new that the app does.

The registry function `staircase_fixture` shows the smallest example.
It borrows Golf Rush mechanics and presentation to exercise the complete
storage path with a different identity. Only the second command registers
the example. Leave that feature off for production builds.

```sh
nix develop -c cargo test --offline --workspace
nix develop -c cargo test --offline --workspace --features solgame-core/contract-fixture
```

The generated checks exercise setup, hints, stock actions, keyboard focus,
pointer hits, undo, saves, history and replay. Existing per-game fixtures
remain the authority for exact deals and winning lines.

## Jokers

`games/jokers.rs` adds two jokers to a finished recipe (`with_jokers`). They are
shuffled in after the ordinary deck, so games without them deal as before. In a
column a joker stands for any card that fits on the one below it; the rules for
that are in `engine/rules/jokers.rs`. It never goes to a foundation, may be set
aside at any time and is not needed for the win.

## Memory games

`games/memory/builders.rs` lays a whole deck face down in rows. With
`PairReach::FromMemory` the only move is `Action::TurnUp`. Such a game has no undo
and no hints, and nothing on screen may tell the player what a hidden card is:
ask `GameSpec::is_memory` before you add something that reads the table.

## Games of poker and cribbage hands

`GameSpec::hands` makes rows of cards earn points, and `WinRule::HandPoints` says how
many points win. The builders in `games/hands` cover squares that the player fills,
squares whose cards change places, and cribbage in rounds. The points are counted in
`engine/hands.rs`, and `RuleGame::hands` tells the app what each row and column is worth.

## The player's own rules

`solgame_core::engine::house_rules` changes a few settings of a built-in game:
cards drawn at a time, redeals, what may start an empty column, how columns
build, how many cards move together and the number of columns, cells and decks.
The changes
are part of the game ID (`klondike-draw1--d2-r1-ea`), and looking up such an ID
rebuilds the rules. Saves, history and favourites therefore need no list of
variants. Two consequences when you edit the registry:

- Never use `--` in a built-in ID.
- Changing the stock or column rules of a released game changes its
  variants too, so bump `rules_revision` as usual.
