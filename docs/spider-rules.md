# Spider profiles

Spider shares a single rules engine across **One Suit** and **Two Suit**.
The one-suit constructor and its seeded deals are unchanged. Two Suit is
currently headless; it is not yet a playable catalog entry.

- One Suit deals eight copies of each rank, all spades. Two Suit deals four
  complete hearts sets followed by four complete spades sets before the
  same version-1 seeded shuffle and deal.
- Build downward by one rank. The destination suit does not need to match.
  A multi-card sequence can move only when exposed, descending, and all
  one suit. An empty column accepts any legal sequence.
- A complete exposed king-to-ace run clears only when every card in it is
  the same suit. Clearing eight such runs wins.
- The stock/deal layout is the same in both profiles. Ten cards are dealt
  as one row only while every column is occupied. Undo restores one legal
  move or stock row together with any reveals and cleared runs.
