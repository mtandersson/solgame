# Buffered tableau transfers

A buffered transfer is a convenience for dragging a visible stack or moving it with the keyboard. It never makes a new ordinary move legal. For games that normally move one card at a time, the engine must prove that every card can be moved through currently empty columns by the ordinary rules. A stack must fit the game's own rank, colour and suit links, and the destination cannot be used as temporary space. Each parked card needs a separate empty column.

The single-card proof covers Emperor, Forty Thieves, Forty and Eight, Deuces, Limited, Maria, Diplomat, Switchback, High Meadow, Pocket Parade, Silver Spire, North Wind, River Junction, Dawn Chorus, Autumn Loop, Streets and Alleys, Fortress, Flower Garden, Beleaguered Castle, Citadel, Chessboard, Castles in Spain, and Stronghold. Each profile is enabled explicitly. Ordinary moves stay single-card and the engine does not add shortcut moves to its hint or Auto candidates. An existing source reveal is preserved. Automatic changes must still agree with the ordinary steps. The shortcut consumes one Undo entry.

Simple Simon, Wildflower and the applicable Spider-family profiles use the suited-packet proof. Whitehead also uses it for mixed-suit stacks within one colour: each suited packet travels separately, and every split must also match Whitehead’s same-colour landing rule. Whitehead permits the shortcut only when explicitly choosing a source and destination; its quick moves, hints and Auto remain ordinary.

Chessboard uses its own bidirectional, suited adjacency, including Ace–King. Citadel’s foundation promotions are opening-deal only. Castles in Spain still reveals exactly the originally covered card as the last selected source card leaves. Stronghold’s single holding cell remains a one-card space and is not compound parking. None of these shortcuts uses or changes a foundation.

Bear River opts in only its three short starting fans as temporary space. An empty long fan stays closed; the destination is never a buffer. Every ordinary step still follows suited adjacency in either direction, including Ace–King, and the three-card pile limit.

FreeCell-family games retain their existing free-cell capacity and rules.

Closed gaps and King-only gaps are not freely reusable buffers. Games that already let a legal run move directly do not need this single-card shortcut. Archipelago and Evening Star use the single-card proof only while their automatic gap-refill supply is empty (waste and stock, respectively). A later draw may re-enable refill and disable buffered moves. The engine checks only whether the supply contains cards. Other mandatory-refill variants do not share these opt-ins. A separate profile is not enabled by name or by similarity to a related game.

## Deferred cases

- Closed gaps (for example Bristol, Baker’s Dozen, Shamrocks, Trefoil and Cruel) provide no spare columns. Rank-limited gaps (for example Fan, Scorpion, Echo Chamber, Royal Fountain and Sun Vault) are not general buffers. Games such as Scorpion already offer direct run movement under different rules. Do not remove any gap restriction to enable this shortcut.
- Archipelago and Evening Star both have compatible single-card links and unrestricted tableau gaps, but refill from the waste and stock, respectively. A future slice may audit transfers after the actual refill source is exhausted, including the reachable post-refill state and exact refill/flip events. Do not enable either automatically.
- Canfield, Spring Well, Hidden Brook and Twin Falls already allow their legal runs to move directly and have refill rules. Thirteens, Simple Pairs, Trusty Twelve, and Sir Tommy refill but do not have the ordinary tableau-to-tableau linked moves required by this proof.
