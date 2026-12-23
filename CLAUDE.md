# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Use rake targets, not bare cargo

Build, lint, test, document and measure coverage through `cargo rake <target>` (targets are in `Rakefile.toml`; `cargo rake list` shows them), not bare `cargo` commands:

| Instead of | Run |
|---|---|
| `cargo build` | `cargo rake build` |
| `cargo clippy` | `cargo rake clippy` |
| `cargo test` / `cargo nextest run` | `cargo rake test` |
| `cargo doc` | `cargo rake docs` |
| `cargo llvm-cov` | `cargo rake coverage` |
| all of the above | `cargo rake` (the `most` target) |

Rake runs each step over the project's cargo-matrix feature combinations, installs the tools it needs, and reports every run's timing to rakemond. A bare `cargo` command does none of that, so the build time is lost. Use bare `cargo` only for what no target covers, such as running one test by name, `cargo run`, `cargo add` or `cargo update`.

## House rules: Rust

These rules are the same in every rust-lang project; change them everywhere or not at all. They apply to all new and changed code, even where this project's lints don't enforce them yet. Older code may still break them: fix what you touch, but don't start a wider cleanup unless asked.

- **No panics; handle every error, in tests too.** No `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, `unimplemented!`, panicking indexing (`x[i]`) or overflow-prone arithmetic. Return `Result` and use `?`, `ok_or_else`, `.get()` and `checked_*`/`saturating_*`. Fuzz targets are exempt, since a panic is their bug signal.
- **Tests return `Result`** and use `?`, with `anyhow::bail!` or `Err(...)` for a wrong variant. `assert!` and `assert_eq!` are fine.
- **Errors:** `thiserror` for typed error enums, `anyhow` with `Context` at application boundaries.
- **Keep every `#[allow]` narrow:** on the smallest item that needs it, with a `reason = "..."`.
- **No glob imports**, including in tests and `pub use`. Name each import.
- **Imports use absolute paths:** `crate::...`, `std::...` or an external crate, never `super::`, `self::` or a bare local module. This includes test modules and re-exports.
- **Prefer leaf names:** import an item and use its short name. Write a fully qualified path only when names collide.
- **Gate imports with their code:** an import used only by `cfg`-gated code gets the same `cfg`.
- **Pin dependencies to an exact `major.minor.patch`**, with no `^`, `~`, `*` or ranges. Add new ones at their latest published version. In a workspace, declare shared dependencies in the root `[workspace.dependencies]` and use `{ workspace = true }` in members.
- **License header:** every source file starts with the MIT/Apache-2.0 dual-license comment (`// Copyright (c) <year> <project> developers`, then the license text).
- **Doc comments on every public item**, explaining why and not just what, with an `# Errors` section on functions that return `Result`.
- **Accessors use `getset`; new builders use `bon`.**
- **Lint headers:** the nightly-gated `#![cfg_attr(nightly, deny(...))]` block goes in every crate root and stays in sync across crates. It does nothing on stable, so check with nightly clippy.
- **Custom cfgs** (such as `nightly` and `coverage_nightly`) are registered with `cargo:rustc-check-cfg` in `build.rs`.
- **Every crate has an `unstable` feature**, even if nothing uses it yet; binaries forward it to their libraries. Don't remove it as unused.

**`unsafe` in this project (as of 2026-12-22):** used to set environment variables for the `emit_and_set` feature (`vergen-lib/src/emitter.rs`).

## House rules: git (GitHub-hosted)

This project is still hosted on GitHub (the `gh` remote), so it doesn't follow the other projects' rule of pushing `master` straight to every remote.

- **`gh/master` is the source of truth.** It is protected and only takes squash-merged PRs, so never push to it directly. Work on a branch pushed to `gh` and open a PR.
- **After a PR merges,** fast-forward local `master` to `gh/master` and push it to `origin`, `gh2` and `gh3`. Delete the merged branch rather than rebasing it: a squash merge makes it look diverged.
- **Full verification runs in the PR pipelines:** a full `cargo rake` is not required before opening or updating a PR.
- **Sign commits:** never turn off `commit.gpgsign`.
- **`legacy/v8` and `legacy/v9`** live only on `gh`, on purpose.

## What this project does

`vergen` is a suite of Rust crates that emit `cargo:rustc-env=NAME=VALUE` instructions from `build.rs`, letting you embed build-time metadata (git SHA, build timestamp, rustc version, sysinfo, etc.) into your binary via `env!()`.

## Workspace layout

```
vergen-lib/       # Core traits, types, and the Emitter — no git dependency
vergen/           # build, cargo, rustc, si features (no git)
vergen-git2/      # git backend using libgit2 (re-exports vergen features)
vergen-gitcl/     # git backend using git CLI subprocess
vergen-gix/       # git backend using pure-Rust gix crate
vergen-pretty/    # Pretty-printer / macro for vergen output
test_util/        # Shared test helpers (git repo fixtures via gix + rand)
scripts/          # fish + PowerShell scripts wrapping cargo-matrix commands
```

Each git-backend crate (`vergen-git2`, `vergen-gitcl`, `vergen-gix`) is a drop-in replacement for `vergen` when git instructions are needed. They re-export all non-git features from `vergen`.

## Key architecture

- **`vergen-lib`** defines the shared types: `VergenKey` (the env-var key enum), `CargoRustcEnvMap` (`BTreeMap<VergenKey, String>`), and the `Add` / `AddCustomEntries` traits that each feature backend must implement.
- **`Emitter`** (in `vergen-lib`) is the central struct that collects entries from all configured backends and writes cargo instructions to stdout.
- Each feature (`build`, `cargo`, `git`, `rustc`, `si`) lives behind a Cargo feature flag and contributes a builder (using the `bon` crate for builder derivation) that implements `Add` to populate the `Emitter`'s maps.
- The `emit_and_set` feature additionally sets the env vars in the current process (useful for testing).
- The `unstable` feature enables nightly-only Rust lint configs.

## Development commands

**Run everything (optional locally; the PR pipelines check it):** `cargo rake`.

**Individual steps:**
```fish
# Format check
cargo fmt --all -- --check

# Clippy (nightly, all feature combinations)
cargo matrix -c nightly clippy --all-targets -- -Dwarnings

# Build all feature combinations
cargo matrix build

# Test all feature combinations
cargo matrix test

# Docs (per crate, with relevant features)
cargo doc -p vergen-lib -F build,cargo,git,rustc,si
cargo doc -p vergen -F build,cargo,emit_and_set,rustc,si
cargo doc -p vergen-gix -F build,cargo,emit_and_set,rustc,si
```

**Running a single test:**
```bash
cargo test -p vergen-gix --features build,cargo,git,rustc,si <test_name>
```

**Code coverage (generates `lcov.info` and HTML report):**
```fish
scripts/run_code_cov.fish
```
Requires `cargo-llvm-cov`.

## Required tools

- `cargo-all-features` / `cargo-matrix` — tests/builds across feature combinations
- `cargo-llvm-cov` — coverage
- nightly toolchain — required for clippy (`cargo matrix -c nightly`)

Git scenario fixtures are generated programmatically at test time by the `test_util` crate (`test_util/src/repo/`, via gix + rand) — there are no git submodules or checked-in testdata to initialize.

## CI

`.github/workflows/` calls the shared `rustyhorde/workflows` reusable workflows, pinned by SHA:

- `vergen.yml` runs rustfmt, nightly clippy, tests and coverage for `vergen` on Linux and Windows (gnu + msvc). It also calls the per-crate `vergen_*.yml` workflows, which run the same chain for each other crate.
- `macos.yml` runs the clippy + test + coverage chain for every crate on `macos-latest`, but only on demand (`workflow_dispatch`, e.g. `gh workflow run macos.yml --ref <branch>`). GitHub-hosted macOS runners are capacity constrained, so macOS is not part of PR CI or the required checks in the `master` ruleset. macOS builds are verified locally.
- `audit.yml` runs `rustyhorde/audit-check` daily, on pushes to master and on PRs.

## Feature flags pattern

Each crate uses `cargo-matrix` with named channels (`default`, `nightly`, `llvm-cov`) configured in `[package.metadata.cargo-matrix]` within each `Cargo.toml`. The `always_deny` / `always_include` fields control which features are excluded/forced per channel. This replaces the need for manually specifying feature combinations.

## MSRV

1.96.0 — enforced in every crate's `rust-version` field and tested in CI. (Raised from 1.95.0 in #519.)

## Advisories

`.cargo/audit.toml` ignores no advisories. If one has to be ignored, add a comment saying which dependency pulls it in and when it can be removed.
