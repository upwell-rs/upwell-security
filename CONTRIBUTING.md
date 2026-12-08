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

Use Conventional Commits. Release-plz owns version bumps and generated changelogs.

## CI and releases

CI runs for pull requests, pushes to `master`, and manual dispatches. Release-plz
runs only after a successful push CI run on `master` and checks out that run's
exact commit. No check is bypassed for release PRs. The release job has OIDC
permission (`id-token: write`); the release PR job does not.
New PR commits cancel obsolete PR checks, while push CI and publication runs are
not grouped together, so a queued release commit cannot be discarded. Only
release PR updates are serialized.

Publishing uses crates.io trusted publishing, with no stored registry token:

1. Publish `upwell-security-core` and then `upwell-security` once using an authorized
   crates.io account. New crate names cannot be bootstrapped through trusted publishing.
2. In each crate's crates.io settings, register the trusted publisher for GitHub
   owner `upwell-rs`, repository `upwell-security`, and workflow filename
   `release-plz.yml`. The workflow currently uses no GitHub environment.
3. Release-plz requests a short-lived publishing token itself through OIDC.
   Do not configure `CARGO_REGISTRY_TOKEN` or add a separate crates.io auth action.

See [release-plz's trusted publishing instructions](https://release-plz.dev/docs/github/quickstart).
The repository must have permission for GitHub Actions to create pull requests.
Set `RELEASE_PLZ_TOKEN` to a repository-scoped GitHub App token or fine-grained PAT
with contents and pull requests write access so release PRs trigger CI. This is a
GitHub credential, not a registry publishing token. The workflow falls back to
`GITHUB_TOKEN` if unset, but PRs created with that token do not trigger CI; required
checks then need an explicit workflow run on the release branch's pull request.

Branch protection and credentials are configured in GitHub, outside this scaffold.
The owner reviews and merges release PRs. This setup does not publish any crates
or change repository settings by itself.
