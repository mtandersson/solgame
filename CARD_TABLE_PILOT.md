# Card-table motion pilot

This test branch uses a source snapshot of the independent MIT-licensed
`card-table` crate at commit `7c55be50cee209366558a088ee0f0e6570309976`. The temporary
snapshot in `vendor/card-table` keeps the branch buildable from a single
checkout, without credentials for a second repository. Make changes to the
standalone crate first; replace this snapshot with a pinned external dependency
once its distribution path is settled.

The crate owns the ordered opening timeline, stagger, flight geometry and
pile stack geometry. The game still owns allowed faces, flip choreography,
table policy, input locks and game rules. The core crate stays graphics-free; the separate renderer package
ships the shared card artwork and Macroquad adapter. Games can use its clipping and picking APIs for future
pile UI without switching away from Macroquad.

The library demonstrates a downstream `Easing` implementation:
`cargo run --manifest-path vendor/card-table/Cargo.toml --locked --example deal`.

Run the desktop game with `nix develop -c cargo run --locked -p solgame-app`.
Start FreeCell or Klondike and watch the source stack shrink as the opening
cards land. Also try Spider’s separate stock-row deal; it does not show the
opening source stack.

## Shared card rendering
Run `nix develop -c cargo run --locked -p solgame-app -- --shared-card-art`
and select FreeCell with Classic faces and Lattice backs. The shared deck
paints full front and back cards, including the opening deal. Alternative
themes, high contrast, four-colour face indices and compact card bands
retain their original paths; without the flag no appearance preference
changes. Other games keep their existing painter.
