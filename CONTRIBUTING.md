# Contributing to Solgame

## Report a bug or suggest a change

Search the repository's issues first. For a bug, include the Solgame version or
commit, operating system, and whether you used the desktop window, terminal or
browser. Describe what you did, what you expected and what happened. For a
gameplay bug, include the game name, deal number, relevant options and moves.

For a rule change, name the exact variant and link to a source that describes
the rule. For security concerns, follow the [private reporting guide](SECURITY.md).

## Make a change

Follow the [README](README.md) to set up a development environment. With Nix
flakes enabled on Linux, run `nix develop` from the repository root.

- Keep rules and deterministic deals in `solgame-core`, and input, layout and
  rendering in `solgame-app`. See [Adding a patience](docs/adding-a-patience.md)
  for new games.
- Add a regression test for a bug fix where possible. Keep existing deals
  replayable when changing rules or shuffling.
- Use original text and artwork or document the source and licence of any
  third-party material. Solgame's code is [GPL-3.0-only](LICENSE).

## Open a pull request

For code changes, run the workspace checks from the repository root.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

Clippy refuses `unwrap`, `expect` and `panic!` outside tests, because a panic
loses the player's open deal. Handle the missing value instead. Where it can
never be missing, use `#[expect(...)]` with the reason.

Try the change in each affected interface. For browser changes, also run
`node scripts/test-web-buffers.mjs` with Node.js installed.

Keep the pull request focused. Use a Conventional Commit title such as
`fix(core): preserve the deal when undoing a draw`. Link the related issue,
explain the change and include steps to verify it. Mention which checks you
ran and any you could not run.
