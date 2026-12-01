# A2.2 capacity snapshot implementation — 25 October 2026

The raw logs listed below were local run artifacts and are absent from this checkout.
Their recorded paths, results and digests are retained.

## Decision and scope

A2.2 implements the additive neutral `careops-core` capacity snapshot described in the [capacity contract](../../design/capacity-core-contract-20261025.md). It provides uniquely identified physical resources, one operational state per resource, opaque capability matching, separate staffed pools, deterministic inventory ordering, state counts and overflow/duplicate checks.

The A2.1 fixtures now drive production capability matching and physical-state conservation. Equipment suitability is expressed as a capability query, while staff counts and resource states remain separate. Matching is descriptive: it does not allocate, reserve, prioritize, interrupt or mutate. The ED package and profile schema are unchanged.

The shared-staff contention schedules and daylight-saving examples in the same fixture remain oracle-only. A3 owns production allocation claims; A2.3 owns calendar adapters, closure/maintenance and turnover behavior. A2.2 does not implement those paths and does not complete phase A2.

## Verification

Executed in `${PRIVATE_HOME}/.codex/worktrees/a13-policy-clocks/careops-sim` at source base `da4024662c5c2cb1c611a7fb48738ba1b11c4fa2`, Rust 1.99.1.

| Command | Result | Evidence |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core --test capacity_calendar_cases --target-dir .artifacts/a2.2-capacity-state/target` | PASS; 7 focused tests | Focused log (`.artifacts/a2.2-capacity-state/focused-tests.log`), SHA-256 `c0fdcc71df6ab6be4c036b03de5f134608f1c5c2383cd53910c68b5f533f93e3` |
| `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a2.2-capacity-state/target` | PASS; 293 passed, 0 failed/ignored across 44 suite result rows | Full log (`.artifacts/a2.2-capacity-state/rust-tests.log`), SHA-256 `b2b8a2a4872c7967c7fc7dbf415b98ddb7d9f51d61518ae4247ed19a0283dc74` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/capacity.rs crates/careops-core/src/lib.rs crates/careops-core/tests/capacity_calendar_cases.rs` | PASS | A2.2 command receipt |
| `git diff --check` | PASS | A2.2 command receipt |

### Tooling deviation

One inline source-edit helper was initially invoked using system Python 3.11.6. I removed and reapplied that edit using the verified repo-local Python 3.15.1 environment; Python 3.11 did not run project tests or leave a tracked/generated artifact. Subsequent repository Python commands used `.venv/bin/python`. This deviation is retained for an accurate handoff.

## Changed paths

- `crates/careops-core/src/capacity.rs` — neutral capacity identifiers, resource states, staff pools, snapshots, matching queries and accounting errors.
- `crates/careops-core/src/lib.rs` — additive module export.
- `crates/careops-core/tests/capacity_calendar_cases.rs` — production tests for capability matching, open-state filtering, physical-state conservation, separate staffing, duplicate IDs, zero staff and overflow, plus the deferred allocation/calendar oracle cases.

No Cargo manifest/lock, public data schema, ED runtime default, or Kairos source/pin changed.
