# Buffered tableau transfers

A buffered transfer is a convenience for dragging a visible stack or moving it with the keyboard. It never makes a new ordinary move legal. For games that normally move one card at a time, the engine must prove that every card can be moved through currently empty columns by the ordinary rules. A stack must fit the game's own rank, colour and suit links, and the destination cannot be used as temporary space. Each parked card needs a separate empty column.

The single-card proof covers Emperor, Forty Thieves, Forty and Eight, Deuces, Limited, Maria, Diplomat, Switchback, High Meadow, Pocket Parade, Silver Spire, North Wind, River Junction, Dawn Chorus, Autumn Loop, Streets and Alleys, Fortress, and Flower Garden. Each profile is enabled explicitly. Ordinary moves stay single-card and the engine does not add shortcut moves to its hint or Auto candidates. An existing source reveal is preserved. Automatic changes must still agree with the ordinary steps. The shortcut consumes one Undo entry.

Simple Simon, Wildflower and the applicable Spider-family profiles use the suited-packet proof. Whitehead also uses it for mixed-suit stacks within one colour: each suited packet travels separately, and every split must also match Whitehead’s same-colour landing rule. Whitehead permits the shortcut only when explicitly choosing a source and destination; its quick moves, hints and Auto remain ordinary.

FreeCell-family games retain their existing free-cell capacity and rules.

Closed gaps and King-only gaps are not freely reusable buffers. Games that already let a legal run move directly do not need this single-card shortcut. Archipelago and Evening Star use the single-card proof only while their automatic gap-refill supply is empty (waste and stock, respectively). A later draw may re-enable refill and disable buffered moves. The engine checks only whether the supply contains cards. Other mandatory-refill variants do not share these opt-ins. A separate profile is not enabled by name or by similarity to a related game.
