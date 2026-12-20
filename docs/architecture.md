# Solgame architecture: scaling from 5 variants to 800+

Status: proposed. Supersedes the "do not design a universal rule language" line in `docs/design.md`; everything else in that document (layer boundaries, stable deals, milestones) still stands.

## Where the code is today

Five playable variants (Klondike draw-1/3, FreeCell, one-suit Spider, Pyramid). Each one is hand-written end to end:

- `solgame-core` has one engine per game (`lib.rs`, `freecell.rs`, `spider.rs`, `pyramid.rs`), each with its own `Move`/`Action`, error type, undo and deal code. `Card`, `Suit`, `Rank` and the SplitMix64 deal RNG are shared.
- `solgame-app` has one table type per game (`table.rs`, `freecell_table.rs`, `spider_table.rs`, `pyramid_board.rs`), one render function per game in `main.rs` (2,365 lines), and a `variant.rs` enum that every new game must be added to by hand.
- `resume.rs` encodes each game's actions in a fixed 4-byte record with per-game opcodes. `history.rs` has its own closed `Variant` enum.

That is fine for five games and unworkable for 800: roughly 2,000 lines per game would be 1.6M lines, and each new game touches core, table, renderer, input, catalog, resume and history. Most of the 800 are small variations on a few dozen mechanics, so the cost per game must drop to "write a rule file and fixtures".

## Decision 1: a bounded declarative rule model, with a Rust escape hatch

Most games are described by:

- **Zones:** named piles with a layout hint (`fan-down`, `stack`, `row`, `pyramid-cell`), initial face state and a role (stock, waste, tableau, foundation, reserve, cell, discard).
- **Deal:** deck spec (decks, suits, rank subset, jokers) and a deal script ("column i gets i+1 cards, last face up", "stock gets the rest").
- **Move rules:** for each source zone kind and destination zone kind, predicates over the moving run and the destination top. Predicates are drawn from a small closed vocabulary: `rank: descending|ascending|wrap|any`, `colour: alternating|same|any`, `suit: same|any`, `empty-accepts: king|any|none`, `max-run: fixed | free-cells-formula | unlimited`, `pair-sum: 13`.
- **Stock policy:** draw N, deal a row, redeals (count or unlimited), what happens on empty.
- **Automatic effects:** flip exposed card, remove completed run, refill from reserve.
- **Win condition:** all cards in foundations, or all zones of a role empty, or N completed runs.

This is a data structure (RON or TOML) interpreted by one generic engine, not a scripting language. Anything outside the vocabulary (Golf-style adjacency, Accordion merging, Pyramid pairing, Canfield-style rotating foundation base) gets either a new named predicate added to the vocabulary, or a Rust `RuleSet` implementation behind the same trait. Adding a predicate is a normal reviewed code change with its own tests. This keeps the engine auditable and keeps the long tail from forcing a language design.

Existing hand-written engines stay as the golden reference: the generic engine must reproduce Klondike seed 5's 127-action replay and the FreeCell, Spider and Pyramid fixtures before the old code is removed.

## Decision 2: one engine interface, many rule sets

```text
trait Game {
    type Action;                       // typed, serializable
    fn new(spec: &GameSpec, deal: DealId) -> Self;
    fn view(&self) -> View;            // zones, cards, face state, hints; no rule logic
    fn legal_actions(&self) -> Vec<Action>;
    fn apply(&mut self, a: Action) -> Result<Events, IllegalMove>;
    fn undo(&mut self) -> bool;
    fn outcome(&self) -> Outcome;      // Playing | Won | Stuck
}
```

- `Action` is one shared, zone-addressed enum (`Move{from: ZoneRef, count, to: ZoneRef}`, `Draw`, `DealRow`, `Pair{a,b}`, `Remove`), so the app, resume, replay and history stop having a codec per game. This is the extraction the design doc said to wait for; five games is the evidence.
- `apply` returns `Events` (card moved, flipped, run completed, win). Animation, sound and the foundation highlight consume events and never decide rules.
- `View` is a flat list of zones with cards, so renderers do not need game-specific types.
- Undo stays snapshot or inverse-event based, chosen per engine; it is internal.
- The core stays headless: no clock, no filesystem, no rendering types.

## Decision 3: one generic table renderer driven by layout hints

Replace `render`, `render_free`, `render_spider` and `render_pyramid` with one renderer that draws `View` zones using layout hints from the game spec (position grid, fan direction, overlap, face-down offset). Hit testing, keyboard focus order and selection come from the same zone list, so mouse and keyboard stay identical by construction. Per-variant UI forks remain forbidden. Split `main.rs` into `input`, `layout`, `render`, `screens` (catalog, history, dialogs) and `app` (frame loop and state machine). Responsive sizing (#16), themes (#19), card faces and backs (#14), animation (#8) and victory (#13) all attach to this shared layer, so each is done once for every game.

Typography (#63) and the flipped playfield (#61, fixed by #62) are also shared-layer work.

## Decision 4: stable game identity and a generic, versioned save format

- `GameId`: a stable string such as `klondike-draw3`, owned by the spec file, never an enum discriminant.
- `DealId = (GameId, rules_revision, shuffle_revision, seed)`. Any rule or shuffle change that alters behaviour bumps a revision and keeps the old spec loadable, so history and resume stay valid.
- Resume and replay store `DealId` plus the ordered `Action` list in one length-prefixed, versioned format (schema version separate from rule revisions). This replaces the per-game 4-byte opcodes in `resume.rs`. Keep atomic replacement, size caps, and "explain and preserve the original on corrupt or unsupported" behaviour. Provide a one-time reader for `SOLGAME-RESUME-2` files.
- `history.rs` keys records by `GameId` string instead of a closed enum, so unknown future games and removed games still display. Importing external score tables (#15) is a separate read-only adapter that produces the same records.
- Storage stays in the app crate, using XDG data directories on Linux.

## Decision 5: catalog metadata lives with the spec

Each spec carries title, family, short original rules text, difficulty and tags, deck and zone summary, and keyboard navigation mode. The catalog (F10) is generated from the loaded specs, so adding a game adds it to search, favorites, recents, shortcut help and statistics automatically. Rules text must be original; never copy text or art from other products.

## Crate layout

```text
solgame-core      cards, deal RNG, Game trait, shared Action/Event/View, generic engine, native rule sets
solgame-games     spec files (data/*.ron), spec loader and validator, spec-to-engine builder
solgame-app       window, input, layout, renderer, animation, screens, persistence
solgame-tools     CLI: validate specs, run solver/random-playout smoke tests, print deals, record replays
```

`solgame-games` can be folded into `solgame-core` at first; split it when the spec count makes compile times or ownership matter.

## Testing strategy

- **Per game, required:** spec validates; a seeded deal fixture pins the first deal; a recorded winning or representative replay passes through `apply` and rewinds through `undo`. Specs without a fixture fail CI-style checks in `solgame-tools`.
- **Engine-level:** property tests that every action from `legal_actions` applies, every illegal one is rejected, undo after any action restores the exact board, and card count is conserved.
- **Equivalence tests:** generic engine vs the five legacy engines on random playouts until the legacy code is deleted.
- **Solvability smoke tests** where games promise winnable deals (FreeCell) via a bounded solver in `solgame-tools`.
- **UI:** the renderer is exercised against `View` snapshots; native interaction checks follow `docs/linux-playtest.md`.

## How to reach 800 games

1. Land the generic engine and port Klondike, FreeCell, Spider, Pyramid onto it with equivalence tests (largest single piece of work, serial).
2. Add the family batches, each mostly spec files plus the occasional new predicate:
   - Klondike family: Draw-3, Thoughtful, Westcliff, Easthaven, Whitehead, Yukon, Russian
   - FreeCell family: Baker's, Eight Off, Seahaven, Forty Thieves variants
   - Spider family: two/four suits, Spiderette, Will o' the Wisp
   - Canfield, Golf, Pyramid, TriPeaks, Accordion, Clock and similar builders and removers
3. Parametric expansion (suits, decks, draw counts, redeal limits, empty-column rules) produces many named variants from one rule family, which is how a collection reaches hundreds without hundreds of mechanics. Count only games with a distinct name, rules text and fixtures.

## Mapping of open issues

| Issue | Relation to this architecture |
| --- | --- |
| #61 / #62 flipped playfield | Shared renderer and viewport mapping; independent of the engine work, merge first |
| #63 typography | Shared renderer; independent |
| #19 table backgrounds, #14 faces and backs | Already shipped for the current shell; must be preserved when the renderer is unified |
| #16 responsive proportions | Shared layout module; do it against the generic zone layout, ideally after the renderer split |
| #17 finish button, #7 autoplay | Become engine-level queries (`finish_plan`, `safe_move`) over the generic `View`; define them per rule family |
| #13 victory animation, #8 animation queue | Consume `Events`; independent of rule sets |
| #6 statistics, #15 history import | Keyed by `GameId`; do the id migration with the generic save format |
| #10 catalog epic | Generated from specs; extend after spec metadata exists |
| #9 variants epic | This document is the plan for it |
| #5 polish epic, #1 first playable epic | Largely delivered; keep open only for their remaining boxes |

## Progress

- Shared types (`Game` trait, `Action`, `Event`, `View`, `GameId`/`DealId`), the declarative spec vocabulary and the generic `RuleGame` interpreter live in `solgame_core::engine`. Klondike (draw 1 and 3) is ported as `engine::klondike::klondike(draw)` and verified against the legacy engine by deal, per-position legality, state and undo equivalence tests plus the seed-5 replay (`crates/solgame-core/tests/generic_klondike.rs`). The app still uses the legacy engines.
- FreeCell is ported too (`engine::freecell::freecell()`, adds cell capacity, `MaxRun::FreeCells`, `DealStep::RoundRobin`), verified by random-playout equivalence tests.
- Spider (1 and 2 suits) is ported (`engine::spider::spider(two_suit)`; adds `Action::DealRow`, `CollectRule`, `DealStep::Heights`, custom `run_suits`), verified the same way.
- Pyramid is ported (`engine::pyramid::pyramid()`; adds `Action::Remove`/`Pair`, `PairRule`, zone `blocked_by` exposure, `WinRule::ZonesEmpty`). All four legacy engines now have generic equivalents; a finished game accepts no further actions (`IllegalMove::GameOver`).
- `engine::assist` provides `foundation_action`, `safe_foundation_action` and `finish_plan` over any spec, matching the legacy advice (Klondike seed-5 replay, FreeCell playouts).
- `solgame_app::generic_table::GenericTable` is the shared-engine controller (focus, selection, undo, autoplay, finish, generic save) for stock/waste/foundation/cell/tableau games; `generic_board::GenericBoard` gives its geometry. Wiring them into `main.rs` replaces the per-game Klondike and FreeCell tables.
- The generic save format lives in `engine::save` (`SaveGame`: `DealId` plus ordered `Action`s, length-prefixed, CRC-checked, schema version separate from rule revisions; replay refuses unknown games and changed revisions). `resume.rs` reads both formats and converts legacy Klondike-family files on load.
- The Klondike family (Klondike, Thoughtful, Whitehead, Easthaven, Yukon, Russian) now runs on the shared engine in the app: `klondike_game::KlondikeGame` adapts `RuleGame` to the old Klondike vocabulary, `table::Table` drives it, and saves are written in the generic format. FreeCell, Spider, Pyramid and Golf tables still use their legacy engines; the unified `View` renderer and retiring the legacy `Game` types are next.

## Order of work

Independent, can start now: #62 merge, #63, #16 measurement.
Serial core: shared `Action`/`Event`/`View` types, then the generic engine with Klondike ported, then the other three ports, then the unified renderer, then the generic save format and `GameId` migration.
After that: spec batches run in parallel, one family per thread.

## Risks

- The vocabulary grows without bound. Mitigation: a predicate needs two games that use it, otherwise write a native rule set.
- Behaviour drift during the port. Mitigation: equivalence tests and pinned replays before deleting legacy engines.
- Hidden-information and scoring games (Pyramid scoring, Vegas scoring, timed play) are outside the first model. Add scoring as a separate event-driven layer later.
- Licensing: original names where needed, original rules text and art, no copied assets.

See [Adding a patience with existing mechanics](adding-a-patience.md) for the current registry workflow.

## Desktop host contract

The current executable exercises `solgame_app::host` in its existing event
loop. Platform adapters own their window, event loop and system dialogs.
The contract uses Macroquad value types for keys, rectangles and vectors.
It needs no graphics context. A native adapter translates its own events and
paints the board in its own view.

1. Build menus from `MENUS`. Supply the active window’s enabled commands and
   toggle values to `Commands`. Resolve a menu notification and its accelerator
   together, then dispatch the returned command once. Route table operations
   through `TableCommand` and keyboard navigation through `shared_keys`.
2. Allocate one `Dialogs` per owner with a stable, distinct `WindowId`.
   Call `begin_frame` before events with monotonic time and the frame delta
   in seconds. Pause the attempt clock and block Auto while the board is
   disabled. Pass the original request back with Accept or Cancel. Ignore
   stale results, restore focus to the returned owner and consume dismissal
   input before the next frame. Only an accepted action may change storage.
3. Fit the unzoomed client with `Projection::fit` and publish its bounds to
   the board layout before constructing `GenericBoard`. Apply zoom and pan
   to the camera. Convert client points to framebuffer units once, then use
   `logical` for pointer input and `device` for painting. Use the same
   `BoardView` for hit testing and pile order. The renderer owns artwork,
   animation and overlays. Respect each card’s face-up flag.
4. Use the same `GenericTable`, `resume::Store` and history as the existing
   application. Save with `GenericTable::save` and `Store::save_generic`.
   Keep the existing application directories, attempt identity and replay
   checks. Platform-specific preferences must not fork the rules or timeline.

Checkpoint confirmation is the first dialog using this boundary. Other
dialogs and the existing per-family adapters remain in the current frontend
until their respective migrations. Native rollout still needs desktop testing.
