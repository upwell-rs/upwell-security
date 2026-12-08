# Contributing

Use stable Rust with `rustfmt` and `clippy`, just 1.42.4, cargo-nextest
0.9.140, and cargo-deny. The minimum supported Rust version is 1.88.0, the floor of the `bon` builder crate.

```sh
rustup component add rustfmt clippy
cargo install --locked just --version 1.42.4
cargo install --locked cargo-nextest --version 0.9.140
cargo install --locked cargo-deny
just check
just test-config
just test
```

`just check` runs formatting, `cargo lint` (the exact CI Clippy command, aliased in
`.cargo/config.toml`), builds, `cargo deny check`, and documentation.
`just test` runs nextest and then doctests. Doctests are separate because nextest
does not execute them. The suite uses one cohort with no retries; introduce
critical/extended cohorts and resource groups when actual tests warrant them.
In CI, tests run on Linux, macOS, and Windows; formatting, Clippy, documentation,
cargo-deny, builds, and the Rust 1.88.0 check run on Linux only.
Run `just msrv` locally after installing it with `rustup toolchain install 1.88.0`.

The facade re-exports core. Add contracts to core without introducing runtime,
transport, storage, or Upwell framework dependencies. New adapters should depend
on core, and get their own crate when there is actual implementation to put there.
Every crate needs a README explaining its role, usage, internal role, and features.
Rust tests live in separate files; compile-fail cases go in `crates/core/tests/ui/`
with trybuild `.stderr` snapshots (regenerate them with `TRYBUILD=overwrite`).
Contract error types are `std::error::Error + Send + Sync + 'static`. Ask before
adding a dependency, and keep `cargo deny check` passing. Document public items and keep async futures `Send`.

Use Conventional Commits. Merge pull requests by squash (or rebase), never with a merge
commit; the squash-merged PR title becomes the changelog entry.

## Releases

Releases run through [release-flow](https://github.com/retrokiller543/release-flow)
(`.github/workflows/release.yml`, `release-plz.toml`); the README there describes the flow.
The workflow publishes only from pushes to `master` or `release/**` that change
`CHANGELOG.md`, so ordinary merges, even ones that touch `Cargo.toml`, start no run.
`upwell-security` and `upwell-security-core` are released in lockstep, with one version, one
changelog and one tag (`v<version>`).

- **Generated changelog.** The release PR writes `CHANGELOG.md` from the conventional commits
  since the last release; never edit it by hand. Write the PR title for a reader of the
  changelog, with `!` for a breaking change.
- **Versions.** The workspace stays at `0.0.0` until the first release, which runs *Release*
  with `version: 0.1.0`: on `master` for a stable `0.1.0`, or on a release branch with `pre: pre`
  for `0.1.0-pre.1`. Never edit the version by hand: the release PR sets it, and merging it
  publishes.
- **Pre-releases** (`X.Y.Z-pre.N`, `X.Y.Z-rc.N`) publish from a release branch named after
  its content (`release/<topic>`). For the stable `X.Y.Z`, squash-merge the release branch into
  `master` at its last pre-release: release-flow's `publish` then writes the changelog since
  that pre-release, sets the stable version, folds the pre-releases' sections in, commits
  `chore: release vX.Y.Z` to `master` and publishes it. Running *Release* on the release branch
  with an empty `pre` first, to set the stable version there, works too.
- **Secrets.** `CARGO_REGISTRY_TOKEN` (crates.io, publish-new and publish-update) and
  `RELEASE_PLZ_TOKEN` (an upwell-rs organization secret: fine-grained, Contents and Pull
  requests read and write, so release PRs trigger CI). If `master` is protected, let the
  workflow's `GITHUB_TOKEN` push the stable release commit to it.

The owner runs *Release* and merges release PRs.
