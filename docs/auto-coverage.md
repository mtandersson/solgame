# Desktop Auto coverage

All desktop games expose **Auto** (toolbar, Edit menu, and
`F7`) while normal board input is enabled. **On** is a preference, not a
promise that the current board has a move the controller can prove safe.
Safe Auto never draws, guesses a sequence, or applies just the first move of
a losing finish plan. The table below describes the default
Safe Auto policies.

| Desktop route | Games | What Auto can do |
| --- | ---: | --- |
| Native Klondike-family | 7 | One foundation move using the route's existing safety policy; not restricted to the endgame. |
| Native FreeCell-family | 4 | One foundation move using the route's existing profile policy; not restricted to the endgame. |
| Native Pyramid | 1 | Prove a complete visible, empty-stock finish using pair/single removals. |
| Native Spider and Spiderette | 4 | Prove a complete visible, empty-stock finish via shifts that immediately collect suited runs. |
| Shared foundation route | 117 | Prove a complete visible, empty-stock finish using direct transfers from tableau, waste, cells, or reserves to foundations. |
| Shared exhausted-fan route | 1 | Trefoil uses the complete foundation finish first. After both manual reshuffles, a legal exposed suited single can also go home safely on its own. |
| Shared removal route | 17 | Prove a complete visible, empty-stock finish using singles, pairs, or groups of cards, as allowed by the variant. |
| Shared target route | 3 | Golf, Golf Rush, and non-wrapping TriPeaks: prove a complete visible, empty-stock finish using moves to one target. |
| Shared collection route | 7 | Prove a complete visible, empty-stock finish via shifts that immediately collect suited runs. |
| Shared pile-merge route | 1 | Accordion: prove a complete visible finish via whole-pile merges without losing cards. |
| Shared gap-grid route | 1 | Gaps: prove a complete visible finish by extending suited rows without undoing completed prefixes or redealing. |
| Shared, no safe route | 2 | Clock is played through turn by turn (see below). Trusty Twelve has no default action that avoids exposing a hidden card. |

The shared test derives families from the registry and checks the actual
controller's first tick on one seeded opening per game. These are structural
capabilities, not estimates of Auto frequency or a successful playtest for
every late-deal position. The native route counts come from the catalog,
with shortcut/dispatch inspection and focused controller fixtures. No
display-server run is required for the audit test.

## Safe cards during play

Games on the shared table with ordinary homes also send single cards home
long before the finish. `assist::safe_foundation_action` reads the rules and
only moves a card that has no other use left:

- Every card that could ever be put on it is home already. In games where
  cards may come back from the homes, such as Gypsy, Auto waits after you
  take one back until your next move.
- Every lower card of its suit is home, in all decks, so another copy of the
  card can go home just as freely.
- Moving it does not change what the stock or a refill brings out later. For example, a waste card stays while cards are turned several at a
  time and the waste can still be turned over.
- No gap is waiting to be filled before the next row can be dealt, as in
  Sunrise Ridge.

A deal in which only Auto has moved cards does not count as started, so
leaving it is not recorded as abandoned.

The move can turn up the card below, as it does by hand. This finds cards in
more than 120 of the 200 games in short random play (see
`tests/safe_foundation.rs` in `solgame-core`). Auto still waits for a complete
finish in these games:

- Games that build up as well as down, such as Alaska and Fortress. The next
  card up may still need the card, even an Ace.
- Games whose homes ignore suit, start at a rank chosen during play that is
  not known yet, or differ from pile to pile, such as Sir Tommy and Bristol.
- Games without homes.

In Cruel, Trefoil and the other games that gather the piles and deal them
again, a card that leaves a pile changes what the next redeal brings. Auto
sends safe cards home there too. A search of 200 Cruel deals found none that
could be won only by keeping such a card back. To keep one anyway, undo the
move; Auto then waits for your next move.

## Clock

Clock never has more than one legal move, so there is nothing to choose. With
Auto on it is played through to the win or the loss, at the pace set by
**Animation speed**. Each turn is the one a manual press would make. Turn Auto
off to stop at any point. No other game in the catalog lacks choices
altogether. A single legal move in another game is left to the player, since
drawing, redealing or letting the deal end can be a choice too.

## Optional forced reveals

Under **Look → Options**, enable **Auto: forced moves may reveal cards** to
allow the case below. It is off by default and does not turn on Auto
itself. The normal pause, timing, manual-input and Undo behavior still
applies, and resuming a saved game does not start automatic play.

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
not automatic tableau rearrangement. Trefoil's finish waits until both
redeals are spent. Then a card that can go home is no longer needed as a tableau support: the
next lower card of its suit is already permanently home. Auto never
redeals or shifts cards between fans. Open reserves are valid sources, as
in Carpet, but Auto still waits if any card remains face down or if the
rest of the deal cannot go directly to the foundations.
Monte Carlo Auto never performs compaction; it only acts if the remaining
visible pairs can finish without it. Like other shared routes, these modes
follow one deterministic sequence and do not search alternate lines.
