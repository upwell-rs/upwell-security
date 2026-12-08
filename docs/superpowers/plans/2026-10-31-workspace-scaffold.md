# Workspace Scaffold Implementation Plan

> Execute inline, checking each deliverable before proceeding.

**Goal:** Establish a usable Rust workspace and CI with foundational traits only.

**Architecture:** A dependency-free core crate defines capability contracts. The
facade re-exports core; integration and mechanism crates follow real implementations.

**Tech Stack:** Rust 2024, Cargo, just, nextest 0.9.140, GitHub Actions, release-plz.

**Spec:** `docs/architecture.md`, informed by `REF.md`.

## Global constraints

- Preserve Apache-2.0 licensing and the existing 0.1.0 workspace version.
- No external Rust dependencies, runtime requirement, or implemented auth flows.
- Use `impl Future + Send` in async contracts and separate test files.
- Keep errors distinct from rejections, denials, and missing records.
- Do not publish, push, or change external repository settings.

## Task 1: Workspace and contracts

- [x] Add shared metadata, path/version dependency wiring, and workspace lints to
  `Cargo.toml` and `crates/core/Cargo.toml`; regenerate `Cargo.lock` offline.
- [x] Add consumer contract tests that fail because the traits are missing.
- [x] Replace the generated sample with the ten contracts and their result types
  in focused leaf modules; re-export them from both crate roots.
- [x] Verify downstream implementations compile and their futures satisfy `Send`.

## Task 2: Contributor and automation foundation

- [x] Add crate READMEs, license, contributor guidance, `justfile`, and nextest config.
- [x] Add CI for formatting, Clippy, docs, crate builds, the feature baseline,
  minimum Rust version, and cross-platform nextest/doctests.
- [x] Gate release-plz on successful CI for the same commit and document credentials
  and initial trusted-publishing setup.

## Task 3: Verification and review

- [x] Run `just check`, `just test-config`, and `just test`.
- [x] Check package contents, metadata, dependency tree, and workflow syntax.
- [x] Review changes against the request, fix findings, and report any checks
  that require hosted runners or external release configuration.
