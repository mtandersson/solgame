# Buffered tableau transfers

A buffered transfer is a drag or keyboard shortcut for moves that are already possible by ordinary play. The engine splits a visible stack into legal units, parks each upper unit in a different currently empty tableau pile, moves the bottom unit, then puts the parked units back in order. The destination never supplies parking. Each step uses the game's own rank, colour, suit, vacancy and capacity rules.

The proof uses visible cards and pile occupancy, not the identity of a covered card. It allows the expected source reveal and rejects unexpected intermediate effects. Any automatic effects in the final position, including Spider collection, must agree with the ordinary steps. The shortcut is one move for Undo/Redo and is saved and replayed as `CompoundMove`; existing ordinary moves, saves, Hint and Auto choices are unchanged.

## Enabled profiles

| Ordinary unit | Games and conditions |
| --- | --- |
| Single card | Emperor, Forty Thieves, Forty and Eight, Deuces, Limited, Maria, Diplomat, Switchback, High Meadow, Pocket Parade, Silver Spire, North Wind, River Junction, Dawn Chorus, Autumn Loop, Streets and Alleys, Fortress, Flower Garden, Beleaguered Castle, Citadel, Chessboard, Castles in Spain, Stronghold. |
| Single card, conditional | Archipelago while its waste is empty; Evening Star while its stock is empty. A draw can bring back the refill rule and disable this shortcut. Checking the refill source reads occupancy only. |
| Single card, per-pile permission | Bear River: only the three fans originally dealt two cards can be used when empty. The long fans stay closed and no fan can exceed three cards. |
| Suited descending packet | Simple Simon, Wildflower, Spider (two and four suits), Spiderette (four suits), Relaxed Spider, Will o’ the Wisp. Whitehead also uses this proof, but the whole moved stack must stay within one colour. |
| Suited descending packet with wrap | Grounds for a Divorce: both suited packets and legal mixed packet boundaries may wrap from Ace to King. Its stock still deals to occupied columns under the ordinary rule. |

Chessboard and Bear River use suited adjacency in either direction, including Ace–King. Citadel's foundation promotions are opening-deal only. Castles in Spain still reveals its originally covered source card at the ordinary step; Stronghold's cell holds one card and is not compound parking.

## What stays separate

- If the variant already moves a legal run directly, keep its direct move. For example, Black Widow and Tarantula have different native group rules; Scorpion also has direct mixed movement and limited empty columns. One-suit Spider has no mixed-suit sequence to add.
- FreeCell-family games retain their existing free-cell capacity and move rules. A native cell is not extra space for these tableau-only proofs.
- Closed gaps (Bristol, Baker’s Dozen, Shamrocks, Trefoil and Cruel) do not supply a buffer. Rank-limited gaps (for example Fan and Echo Chamber) are not general buffers. Do not waive a restriction just to make a shortcut available.
- Other refill profiles are not automatically opted in. Canfield, Spring Well, Hidden Brook and Twin Falls already have ordinary run moves; games without suitable linked tableau moves, such as Thirteens and Trusty Twelve, do not use this proof.

## Adding a variant

1. Confirm the ordinary unit, landing link and reusable gaps in its typed rule profile. Add an explicit opt-in rather than keying off a game name or family.
2. Keep vacancy, capacity, refill, reveal and collection effects intact. Reject a transfer if its ordinary steps cannot reach the same final state without consulting hidden identities.
3. Add a reachable seeded example through the shared input path and check refusal cases (no spare, destination excluded, bad link or effects), one Undo, and exact checkpoint replay. Keep the existing Hint and Auto choices.
