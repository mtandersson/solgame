# Card-table motion pilot

This test branch uses a source snapshot of the independent MIT-licensed
`card-table` crate at library commit `d877c5cfea3476de8bcebe67b743f6cc8e975dab`. The temporary
snapshot in `vendor/card-table` keeps the branch buildable from a single
checkout, without credentials for a second repository. Make changes to the
standalone crate first; replace this snapshot with a pinned external dependency
once its distribution path is settled.

The crate owns the ordered opening timeline, stagger, flight geometry and
pile stack geometry. The game still owns allowed faces, flip choreography,
table policy, input locks and game rules. The core crate stays graphics-free; the separate Macroquad renderer ships no artwork. The optional card-table-assets catalog supplies only the selected packs. Games can use its clipping and picking APIs for future
pile UI without switching away from Macroquad.

The library demonstrates a downstream `Easing` implementation:
`cargo run --manifest-path vendor/card-table/Cargo.toml --locked --example deal`.

Run the desktop game with `nix develop -c cargo run --locked -p solgame-app`.
Start FreeCell or Klondike and watch the source stack shrink as the opening
cards land. Also try Spider’s separate stock-row deal; it does not show the
opening source stack.

## Shared card rendering
Run `nix develop -c cargo run --locked -p solgame-app -- --shared-card-art` and select FreeCell. In Appearance select Classic or Illustrated faces, and independently select Lattice (neutral B-1) or Palace crown backs. Try all four combinations. Other face/back themes retain their original paths; four-colour and high-contrast rendering are not overridden. Existing preferences still work without the pilot flag. Palace crown is a new explicit back choice and is available outside the pilot as well. Compact bands and other boards have not migrated to the shared face painter.
