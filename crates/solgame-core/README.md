# solgame-core

The display-independent rules engine for all games in the [catalog](src/engine/registry.rs). The game accepts typed actions; clients never edit a pile directly. Both mouse and keyboard clients can use the same `can_apply` and `apply` methods.

## Example rules for draw-one Klondike

- Seven tableau columns start with one to seven cards; only the last card of each column is face up.
- Build down in alternating colours. Move a single exposed card or a face-up alternating descending run. Only a king or a king-led run can move to an empty column.
- Foundations are fixed by suit and build up from ace to king. A foundation's top card can return to an eligible column.
- Draw one card at a time. When the stock is empty, the draw action turns the waste into a new stock in the original order; drawing the next card is a separate action. Redeals are unlimited.
- Revealing the next tableau card is automatic. Each successful action, including a recycle or a move that reveals a card, can be undone as a unit.
- The player wins by completing all four foundations.

## Deterministic play

A [deal](src/engine/spec.rs) is identified by its game ID, rules revision, shuffle revision and 64-bit seed. In draw-one Klondike, seed 5 has a full 127-action winning replay in `tests/fixtures/seed-5.replay`. Treat changing the shuffle or initial dealing order as a replay-format change. The headless integration test checks the whole replay and rewinds it to its initial deal.

Run `cargo test -p solgame-core` from the workspace.

## Moving an existing game declaration

Choose a module under `src/games/` by the rule builders the game shares, not
its catalog filter. For example, Emperor and Forty Thieves share a stock and
tableau recipe but keep different display families. The game file owns the
stable ID, factory, catalog text and desktop profile. It selects typed rules
from the family builders; it does not implement a second engine or controller.

Move one small batch at a time. Replace each old registry entry **in place** with
the game's definition, keep prior public factory/ID paths as re-exports, and
preserve the existing rule/shuffle revisions. Check catalog order, complete
metadata, deterministic deals and save/replay against the previous revision
before migrating the next batch.
