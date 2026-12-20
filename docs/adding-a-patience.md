# Adding a patience with existing mechanics

Append one `Definition` to `DEFINITIONS` in
`crates/solgame-core/src/engine/registry.rs`. The catalog derives its size
and the desktop discovers non-native games automatically.

1. Choose a stable lowercase ID using letters, numbers and hyphens. Keep it
   unique across engine IDs, favorite keys, history keys and historical aliases.
2. In the factory, reuse an existing spec and change the new copy with
   `Arc::make_mut`. Set the new ID and title, choose the rule parameters and
   preserve the original game. Keep released rule and shuffle revisions stable.
3. Supply the catalog name, family, rules, difficulty, tags, navigation and
   scoring. Choose `DesktopProfile::DEFAULT` for standard ten-column boards,
   or reuse a compatible profile. For example, `Strip::SevenWaste` gives
   seven columns plus stock and waste. `Grid::Fans(6)` puts six fans in
   each row. Pair games can use `Activation::Pair` and
   `FocusPolicy::PairParticipants`. Pixel geometry lives in the app.
4. Run the tests below. Open the picker, play the new game and check the
   help text and layout. If a new mechanic is needed, add a dedicated
   seeded fixture testing its legal moves, end condition and replay.

The registry function `staircase_fixture` shows the smallest example.
It borrows Golf Rush mechanics and presentation to exercise the complete
storage path with a different identity. Only the second command registers
the example. Leave that feature off for production builds.

```sh
nix develop -c cargo test --offline --workspace
nix develop -c cargo test --offline --workspace --features solgame-core/contract-fixture
```

The generated checks exercise setup, hints, stock actions, keyboard focus,
pointer hits, undo, saves, history and replay. Existing per-game fixtures
remain the authority for exact deals and winning lines.
