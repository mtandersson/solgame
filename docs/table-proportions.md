# Card table proportions (issue #16)

The board is a fixed 1000 x 685 logical canvas that `viewport.rs` letterboxes into the window, so every ratio below holds at any window size; only the uniform scale changes. A 500 px wide window shows cards about 58 px wide, 72 px tall, with 12.5 px corner indices, which stays legible with the bundled DejaVu Sans Bold. Narrower than roughly 400 px the 25 unit index band drops below 10 px; that is the practical minimum window.

Measured from `BoardLayout` (design inputs; the test `layouts_keep_measured_proportions` keeps them in range):

| Layout | Card width / board | Height / width | Gutter / card width | Side margins | Free stack room |
| --- | --- | --- | --- | --- | --- |
| Klondike (7 cols) | 0.117 | 1.239 | 0.171 | 30 / 31 | 175 (7.0 face-up cards) |
| FreeCell (8 cols) | 0.106 | 1.245 | 0.123 | 30 / 31 | 188 (7.5) |
| Spider (10 cols) | 0.086 | 1.256 | 0.105 | 30 / 29 | 259 (10.4) |

Other fixed values: face-up overlap step 25 units, face-down step 13, stack compression scales both uniformly once a column would pass `bottom` (617). Face indices use 25u (classic) or 32u (large index) where u = min(card w, h) / 100, placed at 20u/24u baseline, so the rank and suit sit on the visible 25 unit band.

Decisions: card ratio stays between 1.22 and 1.27 (tall enough for pips, short enough for ten columns); gutters never fall under 10% of card width so drop targets stay distinct; side margins stay symmetric within 2 units. No geometry changed in this pass, so pointer hit testing and saved layouts are unaffected. Dense-tableau check: the worst Klondike column (6 face-down + 12 face-up cards) compresses the 25 unit step to about 12.4 units, so only the top 12 units of each overlapped card show. That clips the bottom of a bold index at normal size; if native playtests show this is hard to read, shrink the face-down step first, since it carries no information.
