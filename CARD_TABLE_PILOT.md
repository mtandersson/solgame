# Card-table motion pilot

This test branch uses a source snapshot of the independent MIT-licensed
`card-table` crate at commit `64e888911f9ac7f16a309c035eeea9ea0d13b253`. The temporary
snapshot in `vendor/card-table` keeps the branch buildable from a single
checkout, without credentials for a second repository. Make changes to the
standalone crate first; replace this snapshot with a pinned external dependency
once its distribution path is settled.

The crate owns the ordered opening timeline, stagger, flight geometry and
pile stack geometry. The game still owns allowed faces, flip choreography,
table policy, input locks and game rules. Both games use one card-table dependency. Its default build is graphics-free; the macroquad and artwork features are independent. Games can use its clipping and picking APIs for future
pile UI without switching away from Macroquad.

In Solgame the library now drives these parts, in every game, since all games
are played on one table:

- `deal_motion.rs`: when each card of a deal leaves and where it is on its way.
- `card_flight.rs`: the path and timing of a card that moves or is taken back.
- `board_render.rs`: the shrinking deck that an opening is dealt from.

The library demonstrates a downstream `Easing` implementation:
`cargo run --manifest-path vendor/card-table/Cargo.toml --locked --example deal`.

## Shared card rendering
Run `nix develop -c cargo run --locked -p solgame-app -- --shared-card-art`.
The Classic and Illustrated faces and the Lattice back (then the neutral B-1)
are drawn by the library in every game. The Palace crown back always is, also
without the flag. All other faces and backs, four suit colours, high contrast,
jokers, very narrow cards and the labels of tightly covered cards keep
Solgame's own drawing.

The library draws from PNG atlases only. Solgame also draws English Pattern and
six backs from SVG when cards are enlarged, takes the player's own faces and has
jokers. The library needs the same before it can draw all cards of Solgame.

## Bringing in main
Merge main into this branch; do not rebase it, so that the first pilot stays in
the history (its last commit is f2ae9f3b).
