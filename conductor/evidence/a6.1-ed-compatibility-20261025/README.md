# A6.1 ED identity compatibility — 25 October 2026

## Accepted scope

A6.1 is accepted for the first reviewed, bounded synthetic ED identity slice at
CareOps source commit `0b1eed98995da2a3c09187458f2fc8bd733ce7dd`. The private
adapter maps each unchanged ED v1 `patient_id` to Core `PersonId`, `EncounterId`
and an encounter `ServiceEpisodeId`; completed ED work closes the episode while
leaving the person active. Input/output schema v1 and all four checked-in fixture
files remain unchanged. See the [adapter and schema decision](../../design/ed-identity-compatibility-20261025.md).

This receipt does not accept the full A6 composition phase. Ward/community
composition, rejected or expired offers, transport cancellation, delayed
discharge, horizon censoring, replication/recovery and noninterference remain for
A6.2–A6.3 and phase review A6.4. It does not claim clinical, operational,
empirical, hosted-CI, stable-public-API or release qualification.

## Review

A source-diff review at `0b1eed9` found no actionable issues. The review checked
plan intent, compatibility boundaries, identity validation, episode lifecycle,
synthetic-only fixtures and focused regression coverage. Formatting and
`git diff --check` passed. The task catalog check passed with 387 records.

## Executed evidence

Working directory: `${PRIVATE_HOME}/.codex/worktrees/a52-review-fixes/careops-sim`
Source revision: `0b1eed98995da2a3c09187458f2fc8bd733ce7dd`
Rust toolchain: `rustc 1.99.1` (selected through `rustup run 1.99.1`)

Commands and outcomes:

- `rustup run 1.99.1 cargo test --locked -j 1 -p careops-ed --lib identity_adapter::tests` — 3 passed.
- `rustup run 1.99.1 cargo test --locked -j 1 -p careops-ed --test a6_1_identity_compatibility_tests` — 1 passed across four fixtures.
- `rustup run 1.99.1 cargo test --locked -j 1 -p careops-ed --test c63_compatibility_replay_performance test_deterministic_replay_and_worker_concurrency` — 1 passed.
- `rustfmt --edition 2024 --config skip_children=true --check crates/careops-ed/src/lib.rs crates/careops-ed/src/identity_adapter.rs crates/careops-ed/tests/a6_1_identity_compatibility_tests.rs` — passed.
- `git diff --check` — passed.
- `python3.15 tools/tasks.py check` — passed, 387 records; prerequisite and DAG integrity valid.
- Four CLI fixture replays using `rustup run 1.99.1 cargo run --locked -j 1 -p careops-ed-cli -- run <fixture> --output <artifact> --overwrite` — all completed successfully.

An earlier broad filtered Cargo invocation attempted to compile all package test targets and failed with `No space left on device`. The named library and integration targets above then compiled and passed serially. No full package suite is claimed. Combined runner transcript SHA-256: `3445a6b555da55cffeff790fe675c25cf6d3276d1fc64302b6fbcd6e9b333399` at this receipt's capture.

## Byte parity

Fixture inputs were hashed at the base revision `e5c5f52bc5699db05d674eebb155e5168e96a8c6`; post-implementation replay input bytes remained identical. The generated JSON outputs matched the pre-change baseline byte-for-byte:

| Fixture | Input SHA-256 | Baseline and replay output SHA-256 |
| --- | --- | --- |
| `nominal_mvp.json` | `71215b7ff4a2b47b38ace339cadac15a68c1c49c9738856ff742e9400c2ff9ae` | `c1af3a5fddaca125e10ed3225c8ea83c018d4e92e55c81c6d5129634e201cd69` |
| `constrained_mvp.json` | `970ee93feffa8867715ff0362615244728d43f446eecf43d733edc3d93624799` | `c2c2c9c3e17215686f7dc69bf0feb4b310b59e62b192741ae4db476c2c3d5cdf` |
| `surge_mvp.json` | `e081b64fdde9a86fc603ca42c3efdc8773c7c482128dce913ffb682a0339921d` | `8dae0be96adc55eec15d2cb01de3b37d1833878b4b46bc3a6de45df54be2697f` |
| `one_patient.json` | `ecc460f58de1958a0a3c2ce8cdb69f24fb95a22a6c4c6c4d793c0975afeb1f53` | `1fe41be8b7a21ed59c5d7213df547aef3ac88a1c2eeaa562ea6cce3b161679bd` |

Ignored run artifacts and the combined transcript are under
`.artifacts/a6.1-ed-compatibility/`; they are local evidence outputs, not tracked
fixtures or release artifacts.
