# Pyramid: single-pass profile

Pyramid is a pairing puzzle rather than a tableau-building game. This document
describes the single-pass profile available in the catalog.

- Use one standard 52-card deck. Lay out 28 face-up cards in seven rows.
  A pyramid card is exposed only when neither of the two positions that
  cover it is occupied.
- Draw one stock card at a time onto the waste. Only its top is available,
  even after the stock runs out. The waste is never recycled.
- Remove two distinct exposed cards whose ranks add to 13. A king (13)
  is removable alone. Aces count as 1, jacks 11, and queens 12; suits do not
  affect pairing. A pair may use one exposed pyramid card and the waste top.
- Clearing all 28 pyramid cards wins, even with unused stock or waste.
  If stock is exhausted and no legal removal remains, the attempt is stuck.
- Undo rolls back exactly one draw or removal, including a full pair.

Other rules allow stock recycling or playing both stock and waste tops.
Those are different conventions, not switches in this profile. Seeded
replay uses a versioned deck order. The play view exposes face-up pyramid
cards, waste top and pile counts, not hidden stock or buried waste cards.

## Saving

Pyramid deals are saved like every other game, as the deal and its ordered
moves (see `architecture.md`). Only in-progress deals can be opened or saved.
