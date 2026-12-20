# Desktop Auto coverage

The current 105 desktop games all expose **Auto** (toolbar, Edit menu, and
`F7`) while normal board input is enabled. **On** is a preference, not a
promise that the current board has a move the controller can prove safe.
Safe Auto never draws blind cards, guesses a sequence, or applies just the
first move of a losing finish plan. The table below describes the default
Safe Auto policies.

| Desktop route | Games | What Auto can do |
| --- | ---: | --- |
| Native Klondike-family | 7 | One foundation move using the route's existing safety policy; not restricted to the endgame. |
| Native FreeCell-family | 4 | One foundation move using the route's existing profile policy; not restricted to the endgame. |
| Native Golf | 1 | Prove a complete visible, empty-stock finish using moves to the target. |
| Native Pyramid | 1 | Prove a complete visible, empty-stock finish using pair/single removals. |
| Native Spider and Spiderette | 4 | Prove a complete visible, empty-stock finish via shifts that immediately collect suited runs. |
| Shared foundation route | 70 | Prove a complete visible, empty-stock finish using only transfers from tableau, waste, or cells to foundations. |
| Shared exhausted-fan route | 1 | Trefoil uses the complete foundation finish first. After both manual reshuffles, a legal exposed suited single can also go home safely on its own. |
| Shared removal route | 9 | Prove a complete visible, empty-stock finish using only pair/single removals. |
| Shared target route | 2 | Golf Rush and non-wrapping TriPeaks: prove a complete visible, empty-stock finish using moves to one target. |
| Shared collection route | 2 | Simple Simon and Scorpion: prove a complete visible, empty-stock finish via shifts that immediately collect suited runs. |
| Shared pile-merge route | 1 | Accordion: prove a complete visible finish via whole-pile merges without losing cards. |
| Shared gap-grid route | 1 | Gaps: prove a complete visible finish by extending suited rows without undoing completed prefixes or redealing. |
| Shared, waits in Safe Auto | 2 | Clock and Trusty Twelve have no default action that avoids exposing a hidden card. |

The shared test derives families from the registry and checks the actual
controller's first tick on one seeded opening per game. These are structural
capabilities, not estimates of Auto frequency or a successful playtest for
every late-deal position. The native route counts come from the catalog,
with shortcut/dispatch inspection and focused controller fixtures. No
display-server run is required for the audit test.

## Optional forced reveals

Under **Look → Options**, enable **Auto: forced moves may reveal cards** to
allow the two cases below. It is off by default and does not turn on Auto
itself. The normal pause, timing, manual-input and Undo behavior still
applies, and resuming a saved game does not start automatic play.

- **Clock:** With Auto on, the game may turn the one card that a manual
  press would turn. It does not inspect a future card or branch between
  outcomes, and stops when the game ends or no turn is left.
- **Trusty Twelve:** Auto may only play the sole legal board move when it
  empties its source pile and a stock card actually remains to refill it.
  The refill uses the normal game rule; it is not a separate draw. When
  several moves are legal, or the only move would not refill a pile, Auto
  waits for you.

## When Auto waits

Several games in the supported rows can still wait even at the end. For
example, Bristol's multiple waste piles are valid sources, but the
foundation proof waits for stock exhaustion and only proceeds if all
remaining cards can go directly home. Fan supports foundation transfers but
not automatic tableau rearrangement. Trefoil waits rather than moving a
single card that could change a future redeal. With both redeals spent,
a card that can go home is no longer needed as a tableau support: the
next lower card of its suit is already permanently home. Auto never
redeals or shifts cards between fans. Flower Garden, Wildflower, Batsford,
and Sir Tommy require manual play from independent reserves/feed when
their contents still prevent an otherwise direct foundation finish.
Monte Carlo Auto never performs compaction; it only acts if the remaining
visible pairs can finish without it. Like other shared routes, these modes
follow one deterministic sequence and do not search alternate lines.
