# Solgame design

Solgame is a native Rust solitaire collection for Linux. Start with a complete, keyboard-playable Klondike game and grow the collection without sacrificing the feel of moving cards around a table.

## Layer boundaries

- **Game core:** owns the deal, board, legal moves, validation, undo history, and win detection. It is deterministic, headless, and does not read the wall clock or filesystem.
- **Desktop app:** turns mouse and keyboard gestures into the same gameplay commands, renders board state, and handles focus. An animation consumes an accepted transition; it cannot change the rules or leave behind a different board if skipped.
- **Local storage:** owns settings, a resumable game, and completed-game records. Keep persistence outside the game core and use platform-appropriate data locations. Use atomic replacement for save files; on an unsupported version or corrupt save, explain the problem and preserve the original.

Keep the first concrete implementation small. Once another game needs the same operations, extract the interface for dealing, querying legal moves, applying moves, undoing, and recognizing completion. Let each variant own its own invariants. The rules are typed data for one shared engine, not a scripting language: see [the architecture](architecture.md).

## Variant coverage

Design for broad coverage, but promote a capability into the shared interface only after a concrete variant exercises it. The table shows architectural probes, not implemented support:

| Probe | Deal and zones | Moves and completion | Target |
| --- | --- | --- | --- |
| Klondike draw-one / draw-three | One deck; tableau, stock, waste, foundations | Alternating-color builds; waste draw count and recycling policy vary; finish via foundations | First engine and first profile-only variation |
| FreeCell | One deck, dealt face up; tableau, cells, foundations | No stock; empty cells and columns change available sequence moves; finish via foundations | Early rule implementation |
| Spider, one suit | Two-deck-size card set; tableau, stock, completed runs | Stock deals one card per column; build and movable sequence rules differ; complete and remove full runs | Early rule implementation, alongside FreeCell |
| Golf | One deck; exposed tableau slots, stock, discard | Remove exposed cards to a shared discard by adjacent rank; no building within the tableau; finish by clearing it | Later probe for non-building removal games |
| Accordion | One deck; linear series of piles, no tableau/foundation layout | Merge eligible piles by rank or suit at specific offsets; compact positions after moves; finish with one pile | Later non-tableau family probe |

**Acceptance:** a new variant that differs only by parameters is added with a versioned profile and fixtures. A variant with novel mechanics gets a rule implementation and fixtures. Both use the same desktop shell, input routing, and rendering components. Variant layouts may describe different zones and arrangements; they do not get per-variant UI forks. Avoid forcing every game into seven tableau columns or four foundations. Do not claim family coverage until representative games have run end to end.

## Stable deals and history

A reproducible deal identifies a rule profile and its revision, a deal algorithm revision, and a seed. Pin the meaning of that tuple with known-deal fixtures rather than depending on a library's current shuffle internals. A rule or shuffle change that produces different behavior must get a new revision. Distinguish the file schema version from both revisions.

Resume restores the same in-progress board, turn history, and elapsed play time. Replay starts a fresh game from the original deal; viewing or reopening history must not record a duplicate result. Store local completed-game records with a unique game ID, deal ID, result, elapsed play time, move count, and completion time. Document how undo contributes to the move count before exposing it as a statistic.

## Milestones and acceptance

1. **Playable draw-one Klondike.** A fresh Linux checkout builds. Mouse and keyboard can each deal, draw, move stacks, undo, and win without switching input methods. Resizing preserves legibility and keyboard focus.
2. **Polished play.** Deal, move, and undo animations have a reduced-motion path and converge on the same board. Optional foundation autoplay is conservative, interruptible, and undoable. Local history can display games played, wins, and streaks.
3. **Prove the variant boundary.** Add draw-three Klondike as a profile, and FreeCell and one-suit Spider as early rules probes using the same presentation shell. Verify the capability matrix with rule fixtures and playthroughs. Use Accordion later to check that the shell does not assume a tableau.
4. **Find, resume, and replay.** Provide a keyboard-accessible game picker with short original rule summaries, favorites, and recent games. Verify that quitting mid-game and reopening restores the exact state. Verify that replay does not change completed records.
5. **Desktop readiness.** Try 100%, 150%, and 200% display scaling and both ordinary and reduced motion. Install and launch the chosen distribution package on a clean Linux environment.

## Pull requests

Link the issue and state the observed behavior, tests run, and anything not verified. Run workspace formatting, lint, and tests; add deterministic regression fixtures for changes to gameplay or persisted data. For UI changes, exercise a relevant native Linux interaction with both input methods where applicable. Keep dependencies and assets traceable to their licenses and provenance; use original project documentation and graphics. Keep development in the private repository. A future public release starts from a separate reviewed repository, not a visibility change to the development repository.
