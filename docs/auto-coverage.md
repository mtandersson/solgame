# Desktop Auto coverage

The current 100 desktop games all expose **Auto** (toolbar, Edit menu, and
`F7`) while normal board input is enabled. **On** is a preference, not a
promise that the current board has a move the controller can prove safe.
Auto never draws blind cards, guesses a sequence, or applies just the first
move of a losing finish plan.

| Desktop route | Games | What Auto can do |
| --- | ---: | --- |
| Native Klondike-family | 7 | One foundation move using the route's existing safety policy; not restricted to the endgame. |
| Native FreeCell-family | 4 | One foundation move using the route's existing profile policy; not restricted to the endgame. |
| Native Golf | 1 | Prove a complete visible, empty-stock finish using moves to the target. |
| Native Pyramid | 1 | Prove a complete visible, empty-stock finish using pair/single removals. |
| Native Spider and Spiderette | 4 | Prove a complete visible, empty-stock finish via shifts that immediately collect suited runs. |
| Shared foundation route | 66 | Prove a complete visible, empty-stock finish using only transfers from tableau, waste, or cells to foundations. |
| Shared removal route | 9 | Prove a complete visible, empty-stock finish using only pair/single removals. |
| Shared target route | 2 | Golf Rush and non-wrapping TriPeaks: prove a complete visible, empty-stock finish using moves to one target. |
| Shared, no productive route | 6 | Toggle works but the current Auto planner cannot advance these games, even in otherwise eligible positions. |

The shared test derives families from the registry and checks the actual
controller's first tick on one seeded opening per game. These are structural
capabilities, not estimates of Auto frequency or a successful playtest for
every late-deal position. The native route counts come from the catalog,
with shortcut/dispatch inspection and focused controller fixtures. No
display-server run is required for the audit test.

## Gaps and next steps

- **Simple Simon, Scorpion:** Winning shifts collect complete runs
  automatically; they have no direct move to a foundation. The shared
  controller selects the foundation-only proof instead. These two specs
  match the typed collection policy already used by native Spider.
  Connecting it to the shared controller is the smallest reusable extension.
- **Accordion:** Needs legal tableau-to-tableau merges to reach one pile.
  No foundation, target, or removal policy models those merges.
- **Gaps:** Wins by rearranging cards into suited rows; placement and the
  optional redeal have no matching proof. Redeal should not be automated.
- **Clock:** The forced reveal/advance chain involves hidden cards and has
  no Auto policy. Whether hands-free execution of forced actions is
  desirable is separate from the current no-reveal proof.
- **Trusty Twelve:** Winning consumes the final stock card via refill.
  Requiring an empty stock leaves only an already-won position; the existing
  planner also does not perform its tableau move/refill sequence.

Several games in the supported rows can still wait even at the end. For
example, Bristol's multiple waste piles are valid sources, but the
foundation proof waits for stock exhaustion and only proceeds if all
remaining cards can go directly home. Fan supports foundation transfers but
not automatic tableau rearrangement. Flower Garden, Wildflower, Batsford,
and Sir Tommy require manual play from independent reserves/feed when
their contents still prevent an otherwise direct foundation finish.
Monte Carlo Auto never performs compaction; it only acts if the remaining
visible pairs can finish without it. Like other shared routes, these modes
follow one deterministic sequence and do not search alternate lines.
