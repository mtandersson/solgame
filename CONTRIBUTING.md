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

GitHub runs the checks on every pull request, and `main` needs **CI passed**.
That one waits for the
others, so a new job is added to its `needs` in `ci.yml` and no setting changes.
The job on a Mac is for information only. Changes to documentation alone skip
the builds.

## Commit messages

The [release notes](https://github.com/mtandersson/solgame/releases) are made from the commit subjects and hold
only what has changed in the app itself. The type decides what gets in:

- `feat`, `fix` and `perf` change something that players notice in the app. Write
  the subject for them, and keep other work in a commit of its own.
- `build` is for packages, downloads, dependencies and installation, `ci` for
  workflows and releases, also when players benefit from them.
- Use `docs`, `test`, `refactor` or `chore` for other work inside the project.
- Mark a breaking change with `!` before the colon and explain it in a
  `BREAKING CHANGE:` footer.

Commits that only touch `.github`, `docs`, `packaging` or `scripts` never reach the
notes, whatever their type. To correct a note after the merge, add the right commit
message to the description of the merged pull request, between
`BEGIN_COMMIT_OVERRIDE` and `END_COMMIT_OVERRIDE`. It replaces the message of every
commit there, so with several commits the note is repeated.

## Releases

[Release Please](https://github.com/googleapis/release-please-action) keeps a
pull request open with the next version and its release notes in `CHANGELOG.md`,
and updates it when `main` changes. Nothing is published until a maintainer
merges it, so leave it open until it is time for a release.

Read the version and the notes first. Merging tags the version, publishes it on
GitHub and then builds and attaches the packages for Linux, Windows and macOS.
Check that they are there before telling anyone. If this stops halfway, start the
failed jobs again. The browser version does not wait for releases: it follows `main`.

Release Please acts as a GitHub App, so that the checks run on its pull request.
The app needs read and write access to Contents, Issues and Pull requests in
this repository. Its ID is the Actions variable `RELEASE_APP_ID` and its private
key the Actions secret `RELEASE_APP_PRIVATE_KEY`.

The app for macOS takes updates that are signed with the Actions secret
`SPARKLE_PRIVATE_KEY`. Its public half is the variable `SPARKLE_PUBLIC_KEY`. With
another pair, installed copies stop updating. Nothing is released until both
variables are set. Look at the optional job on a Mac
before a release, as it is the only one that opens the app there.

To try the packages on Linux, build with `cargo build --locked --release -p solgame-app`
and run `packaging/appimage.sh` or `packaging/flatpak.sh` with the program and
the name of the new file.
