# solgame-core

Display-independent draw-one Klondike. The game accepts typed actions; clients never edit a pile directly. Both mouse and keyboard clients can use the same `can_apply` and `apply` methods.

## Rules in this variant

- Seven tableau columns start with one to seven cards; only the last card of each column is face up.
- Build down in alternating colours. Move a single exposed card or a face-up alternating descending run. Only a king or a king-led run can move to an empty column.
- Foundations are fixed by suit and build up from ace to king. A foundation's top card can return to an eligible column.
- Draw one card at a time. When the stock is empty, the draw action turns the waste into a new stock in the original order; drawing the next card is a separate action. Redeals are unlimited.
- Revealing the next tableau card is automatic. Each successful action, including a recycle or a move that reveals a card, can be undone as a unit.
- The player wins by completing all four foundations.

## Deterministic play

Shuffle version 1 and a 64-bit seed identify a deal. Seed 5 has a full 127-action winning replay in `tests/fixtures/seed-5.replay`. Treat changing the shuffle or initial dealing order as a replay-format change. The headless integration test checks the whole replay and rewinds it to its initial deal.

Run `cargo test -p solgame-core` from the workspace.
