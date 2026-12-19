# Spider profiles

Spider shares the same rules across **One Suit**, **Two Suit** and **Four Suit**.
The one-suit constructor and its seeded deals are unchanged. All three profiles are playable from the catalog.

- One Suit deals eight copies of each rank, all spades. Two Suit deals four
  complete hearts sets followed by four complete spades sets before the
  same version-1 seeded shuffle and deal. Four Suit uses two complete
  decks with distinct physical card instances.
- Build downward by one rank. The destination suit does not need to match.
  A multi-card sequence can move only when exposed, descending, and all
  one suit. An empty column accepts any legal sequence.
- A complete exposed king-to-ace run clears only when every card in it is
  the same suit. Clearing eight such runs wins.
- The stock/deal layout is the same in all profiles. Ten cards are dealt
  as one row only while every column is occupied. Undo restores one legal
  move or stock row together with any reveals and cleared runs.


Save / Continue uses the same local slot for all profiles. The version-2
checkpoint uses profile tag 3 for One Suit, 6 for Two Suit, and 7 for Four Suit, with
shuffle version 1 for all three. The existing four-byte Spider actions are
unchanged: deal a row or move a suffix by source, index, and destination.
Loading replays legal actions with the tagged deck, rebuilding undo and
the exact cards. Local outcome history distinguishes the three profiles
with IDs `spider-1`, `spider-2`, and `spider-4`. Replaying an outcome starts a new
attempt with the original profile and seed.
