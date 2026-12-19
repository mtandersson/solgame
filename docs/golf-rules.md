# Golf: non-wrapping profile

This is a headless Golf engine, not yet available in the game catalog.

- Use one standard 52-card deck. Lay out seven columns of five face-up cards
  each, then one face-up card to start the waste. The remaining 16 cards
  are the face-down stock.
- Only a card at the free end of a column can move to the waste. Its rank
  must be exactly one higher or lower than the current waste top. Suits
  do not matter. Ace connects only to two; king connects only to queen.
- Draw one stock card onto the waste at any time before winning, even if a
  tableau move exists. Stock is one-way: there are no redeals or plays from
  the waste.
- An empty tableau wins, regardless of stock remaining. With cards still in
  the tableau, no stock and no legal play, the deal is stuck.
- Undo rolls back one draw or play, including the final winning play.

Shuffle version 1 deals the columns from left to right, five cards per column
from covered end to free end, before the initial waste card. The view exposes
only the face-up columns, the waste top and pile counts.

## Local checkpoint encoding

An in-progress Golf deal uses profile ID **5** in the existing v2 checkpoint.
IDs 0–4 are unchanged. Action records are `[0, 0, 0, 0]` for drawing and
`[1, column, 0, 0]` for playing from column 0–6. The saved seed and legal
timeline rebuild the exact board and undo stack. Extra bytes, invalid columns,
illegal replay actions and terminal Golf deals are rejected.

## Local outcomes

Golf wins use the native history tag `golf-1` and appear in F5 along with Golf
summary totals. A win is recorded once under the original attempt ID,
including a win after resuming or undoing. A stuck board does not record an
outcome by itself; the player can still undo. Replacing a moved, unwon deal
(including a stuck one) records abandonment using the shared convention.
Continuing the same saved attempt does not count as replacing it. If that
attempt was previously marked abandoned and later wins, its single outcome
is a win in the totals.
