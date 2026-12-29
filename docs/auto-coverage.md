# Desktop Auto coverage

All desktop games expose **Auto** (toolbar, Edit menu, and
`F7`) while normal board input is enabled. **On** is a preference, not a
promise that the current board has a move the controller can prove safe.
Safe Auto never draws, guesses a sequence, or applies just the first move of
a losing finish plan. The table below describes how Auto proves a complete
finish; the games added since are not in its counts. During play it also sends
[safe cards](#safe-cards-during-play) home, which matters more.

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
| Shared collection route | 34 | Prove a complete visible, empty-stock finish of runs that leave when they are whole or stay as the finished columns, by moves that each join cards belonging together. Runs may be in suit or alternate in colour, and cards may come from cells and reserves. |
| Shared pile-merge route | 1 | Accordion: prove a complete visible finish via whole-pile merges without losing cards. |
| Shared gap-grid route | 10 | Gaps, Free Parking, Galary, Jungle, Spaces and Aces, Maze, Paganini II, and Montana, Blue Moon and Red Moon with two decks: prove a complete visible finish by extending suited rows without undoing completed prefixes or redealing. |
| Shared, no safe route | 17 | Clock is played through turn by turn (see below). Trusty Twelve has no default action that avoids exposing a hidden card. PileOn, German Patience and Bavarian Patience have no foundations, and the player sorts the piles. In Pas de Deux every exchange is a choice. |

The shared test derives families from the registry and checks the actual
controller's first tick on one seeded opening per game. These are structural
capabilities, not estimates of Auto frequency or a successful playtest for
every late-deal position. The native route counts come from the catalog,
with shortcut/dispatch inspection and focused controller fixtures. No
display-server run is required for the audit test.

## Safe cards during play

In every game that is won by filling homes, Auto also sends single cards home
long before the finish. `assist::safe_foundation_action` reads the rules:

- **The first two cards of a home always go**, from anywhere, with any number
  of decks. For most games these are the Aces and Twos.
- **A later card goes when it has no other use:** every card that could lie on
  it is home, or would go home by itself as soon as it is free. With both red
  Aces home a black Three goes, since a red Two would go home rather than lie
  on it.
- A later card stays while moving it would change what the stock or a refill
  brings out. A waste card stays while cards are turned several at a time and
  the waste can still be turned over. Where the next stock card
  turns up by itself, as in Fly, a card goes home straight from the waste.
- Where several homes take the card, it goes to the one with most cards still to
  come, such as a bare Ace before a home that only lacks a Two and an Ace. The quick move to a home chooses the same way.
- After you undo a move or take a card back from a home, Auto waits for your
  next move.

Kings in Pyramid and other cards that are only ever removed alone also leave
at once (`assist::safe_single_removal`). In Neighbour they
stay, because the cards close up after them and other cards then touch. In Camelot
the Tens stay, because every gap must be filled before more cards can leave. In Apophis
and Anubis a King on a waste stays while the wastes can be turned over, because it
decides which waste the later cards come to.

A deal in which only Auto has moved cards does not count as started, so
leaving it is not recorded as abandoned. The move can turn up the card below,
as it does by hand.

A card that leaves does sometimes matter: it changes the next redeal in Cruel,
the order of the waste in Klondike Draw 3, and what an unordered group can land
on in Yukon. A search of 80 deals each of 13 games found no deal that it proved
could be won only by keeping a card back; many deals were too large to decide.

### Where Auto waits on purpose

`tests/safe_foundation.rs` in `solgame-core` plays every game in the catalog and
fails when Auto leaves the first or second card of a home lying, except here:

| Games | Why |
| --- | --- |
| Black Hole, Robert, Wasatch, All in a Row, Flake (one or two decks), Sticko | The only home goes up and down, so each card is a choice. |
| All in a Row II | You choose when a row is complete. |
| Ace of Hearts | The four Twos compete for the only home. |
| Measure, Double Measure, Circle Nine, Beacon, Dolphin, Double Dolphin, Four Leaf Clovers, Napoleon’s Tomb | Cards of one rank compete for the only home, or for the one in the middle. |
| Dimensions | A card fits several homes. |
| Vague, Anno Domini | You choose the card that starts a suit, or which suit starts where. |
| Binary Star, Eliminator, Take Away 8, Ants, Striptease, Uintah, Double Uintah, Bobby, Dutch Solitaire | The homes go up and down, so each card is a choice. |
| Calculation, One234, Appreciate, Betsy Ross, Royal Rendezvous, Imaginary Thirteen, Senior Wrangler | The homes count in different steps, and a card fits several. |
| Castle’s End, Chessboard, Double Fives, Dutchess, Lasker, Morphy, Nine Across, Selective Castle, Selective FreeCell, Signora, Double Signora, Colonel, Roman, Terrace, Queen of Italy, General’s Patience, Madame, Big Terrace, Admiral’s Patience, Empress of Italy, Diamond Mine | You choose the rank the homes start at. |
| Carousel, Great Wheel, Greater Wheel | Only the Aces: they share a home, red and black in turn, so which one goes is a choice. The last card of a column also stays while the waste is too short to fill the column again. |
| Union Square, Solid Square, Boomerang and Frames | Every card: a foundation goes up and down again, and each card may hold others on a column until it is needed. |
| Bebop | Only the last open card of a column: taking it deals the hidden cards below to the other columns. |
| Rouge et Noir, Rouge Forty, Diavolo, Lady Cadogan, Forty Devils | Half of the cards go home in whole runs, so you choose which cards those take. |
| Osmosis, Peek, Open Peek, Bridesmaids | Only the first card of a home: an earlier home waits for less, so you choose which suit gets it. The last suit has no choice and goes. |
| Osmium, Open Osmium, Genesis, Genesis Plus | You choose the order of the ranks, so Auto only plays ranks that another home already has at that place. |
| Stalactites, both ways of building | Homes take any suit, so cards of one rank compete for few places. Only the last card of a rank goes. |
| Braid, Big Braid, Long Braid, Napoleon, Der kleine Napoleon, The Little Corporal, Bonaparte | Only the card that decides whether the homes go up or down. |
| Dial | You choose which colour comes first at each hour. |
| German Clock | You choose the order of the suits. Auto plays a suit only where another hour already has it at that place. |
| Choice | A card home decides which suit comes next on all eight homes. Auto plays a suit only where another home already has it at that place. |
| Rosamund's Bower | The only home takes any suit, so equal cards compete for it. |
| Moojub | The player chooses which home is started or continued next. |
| S Patience | Homes of any suit start at different ranks, so a card fits several of them. Only the last card of a rank goes. |
| Cone, River Junction, Spiral Court | A gap must be filled before the next row, and any card may be the one you want there. |
| Virginia Reel, Three Up, Blue Jacket | Only the Aces in the rows, while the stock holds cards: a gap there must be filled before the next deal. |
| Floradora, Big Bertha | Only the Kings, which may still hold a Queen. |
| Bisley, Gilbert, Box Kite and others where some homes go up and some down | Only a King or Queen that a lower card still out could be laid on. |

Games without homes, such as Golf, Aces Up and the pairing games, are choices
all the way; there Auto only plays out a proven finish.

## Clock

Clock never has more than one legal move, so there is nothing to choose. With
Auto on it is played through to the win or the loss, at the pace set by
**Animation speed**. Each turn is the one a manual press would make. Turn Auto
off to stop at any point. No other game in the catalog lacks choices
altogether. A single legal move in another game is left to the player, since
drawing, redealing or letting the deal end can be a choice too.

## Optional forced reveals

Under **Options → Game**, turn on **Auto may uncover new cards** to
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
