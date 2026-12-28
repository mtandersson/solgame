# Responsive card table measurements

## Current layout

The nominal board is 1000 × 685 units. At 100% zoom the viewport can also
limit card size using the display's physical dimensions. In a wide window,
`BoardLayout::spread` increases the distance between column centres up to
1.25 card widths, then splits the remaining space between the side margins.
In a tall window, `step_growth` lets stacked cards spread up to 1.7 times
their chosen spacing. See [board.rs](../crates/solgame-app/src/board.rs)
and [viewport.rs](../crates/solgame-app/src/viewport.rs).

## Historical measurements

The following Klondike measurements and spacing comparison come from the
layout at commit `5e9d4ca4`. They explain the original design choices.
Use the regression tests below for the current layout.

### Klondike on Linux

These measurements use the Classic vector face at three Xvfb client sizes.
Width share uses the whole playable horizontal span. The other dimensions
are projected pixels rounded to one decimal place.

| Client | Width share | Card | Corner radius | Column gap | Normal band | Dense band |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1920 × 1080 | 9.61% | 184.5 × 228.6 | 13.4 | 88.8 | 39.4 | 21.7 |
| 1280 × 800 | 10.68% | 136.6 × 169.3 | 10.0 | 42.0 | 29.2 | 16.1 |
| 800 × 550 | 11.70% | 93.6 × 116.0 | 6.8 | 16.0 | 20.0 | 11.0 |

Height is 145/117 of width. Corner radius is 7/96 of width. Stock and waste
align with columns one and two. The foundations align with columns four
through seven, leaving the third position for controls. The gap below the
top row is 44/145 of card height. Draw-three fans vertically by 25/145 of
card height and only the top waste card is playable.

| Client | Top y | Stock x | Waste x | First to last foundation x | Gap below |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1920 × 1080 | 170.3 | 47.3 | 320.5 | 867.0–1686.7 | 69.4 |
| 1280 × 800 | 126.1 | 35.0 | 213.7 | 571.1–1107.2 | 51.4 |
| 800 × 550 | 87.4 | 24.0 | 133.6 | 352.8–681.6 | 35.2 |

### Spacing comparison

A stress column with six backs and thirteen faces needs 378 reference units
above the final card at normal spacing (6 × 13 + 12 × 25). Only 189 fit.
Uniform compression gives each face 12.5 units. Compressing backs first to
four units gives each face 13.75 units, a 10% gain. This informed the choice to compress backs first.
A short run keeps the normal 25-unit bands.

For visual comparison, render a short run and two king-to-ace runs using
the same Classic rank and suit drawing code at the three band heights.
At 800 × 550, the uniform and back-first candidates expose 10 and 11 pixels
respectively. The ten fits beside its pip in both. The smaller black suits
are hardest to distinguish at this size. Rounding the back-first rank size
to the nearest font unit gives 9.6 projected pixels instead of 8.8. The suit
diameter is 52% of band height, about 5.7 pixels. At both desktop sizes the
ten and suit fit with visible separation from adjacent ranks.

## Regression checks

Run `cargo test --locked -p solgame-app` to check the layout and input together.

- `wide_spans_spread_piles_symmetrically_and_reset` checks horizontal spacing.
- `a_tall_window_gives_its_room_to_long_columns_and_not_to_the_rows_above`
  checks how extra height is shared.
- `klondike_slots_align_with_tableau_across_window_shapes` checks the three
  window shapes, relative widths, gutters and top pile alignment.
- `condensed_indices_fit_exposed_bands_at_nominal_and_narrow_scales` uses
  actual column geometry for both Classic and Large Index.
- `layouts_keep_measured_proportions` checks Klondike, FreeCell and Spider.
  At nominal width their cards occupy 11.7%, 10.6% and 8.6% of the board.
  All three keep a height/width ratio of 1.22–1.27 and a gutter of at least
  10% of card width.
