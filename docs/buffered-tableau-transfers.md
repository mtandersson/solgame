# Buffered tableau transfers

A buffered transfer is a convenience for dragging a visible stack or moving it with the keyboard. It never makes a new ordinary move legal. For games that normally move one card at a time, the engine must prove that every card can be moved through currently empty columns by the ordinary rules. A stack must fit the game's own rank, colour and suit links, and the destination cannot be used as temporary space. Each parked card needs a separate empty column.

The single-card proof covers Emperor, Forty Thieves, Forty and Eight, Deuces, Limited, Maria, Diplomat, Switchback, High Meadow, Pocket Parade, Silver Spire, North Wind, River Junction, Dawn Chorus, Autumn Loop, Streets and Alleys, Fortress, and Flower Garden. Each profile is enabled explicitly. Ordinary moves stay single-card and the engine does not add shortcut moves to its hint or Auto candidates. An existing source reveal is preserved. Automatic changes must still agree with the ordinary steps. The shortcut consumes one Undo entry.

Simple Simon, Wildflower and the applicable Spider-family profiles have their own already-verified suited-packet shortcut. FreeCell-family games retain their existing free-cell capacity and rules.

Closed gaps and King-only gaps are not freely reusable buffers. Games that already let a legal run move directly do not need this single-card shortcut. Whitehead's legacy input and replay path, and variants with mandatory gap refills, remain separate review work. A separate profile is not enabled by name or by similarity to a related game.
