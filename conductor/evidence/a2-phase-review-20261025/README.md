# A2 phase review — 25 October 2026

The original run logs and command receipts under `.artifacts/` are retained with the local source checkpoint.

## Decision

A2 is accepted for the synthetic repository implementation scope. The integrated baseline covers A2.1 calendar/capacity oracles, A2.2 neutral capacity snapshots and capability matching, and A2.3 explicit calendar/lifecycle queries. This acceptance does not implement team allocation, shared staff claims, staffing calendars, real recurrence/timezone resolution, or clinical/operational capacity validation. Those remain outside A2 and retain their later plan gates.

## Coordinator review

Reviewed the A2.1 oracle and its fixture, A2.2 snapshot implementation/evidence, and A2.3 committed source, fixture-driven tests, result record, and package log. The A2.3 query is read-only and requires snapshot state Open, capability match, and explicit calendar Open. Missing/gap coverage is Unknown; closure and maintenance block only new work; existing Occupied/Reserved state is not evicted; Cleaning/Unavailable remain ineligible. Zero demand stays separate from unavailable resource state. The adapter performs checked UTC-minute plus explicit-offset mapping and does not choose a timezone policy.

The packet's “duplicate resource schedules/IDs” wording was interpreted against its per-resource interval interface: multiple non-overlapping windows for one resource are required and accepted; overlapping intervals are rejected. No code change or behavior outside the reviewed lifecycle contract was needed during integration review.

## Integrated verification

The current integrated A2.3 source was tested at commit `ca60d0bd2e54e7a1018fffd3e76a339b02a9126f` with Rust 1.99.1:

| Check | Result | Evidence |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a2.3-capacity-lifecycle/target` | PASS; 298 passed, 0 failed/ignored across 45 suite result rows, including A2.1 and A2.3 integration tests | [Package log](../../../.artifacts/a2.3-capacity-lifecycle/package-test.log), SHA-256 `4730cd88169d52f444818e77fcad0ee4b79c542b8aff7366d0535beb8b08a322` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/capacity.rs crates/careops-core/tests/capacity_lifecycle_tests.rs` | PASS | [A2.3 result](../../../.artifacts/a2.3-capacity-lifecycle/result.json) |
| `git diff --check` | PASS | A2.3 command receipt; review checkout was clean before registry changes |
| `.venv/bin/python tools/tasks.py build` and `tools/tasks.py check` | PASS; catalog rebuilt and all 387 tasks valid | [Build log](../../../.artifacts/a2-phase-review-20261025/tasks-build.log); [check log](../../../.artifacts/a2-phase-review-20261025/tasks-check.log) |
| `.venv/bin/python tools/context.py check` | PASS; 24 tracks, 105 milestones, 1,907 local links, 0 errors | [Context log](../../../.artifacts/a2-phase-review-20261025/context-check.log) |

The A2.1 and A2.2 scoped implementation receipts remain linked from the [track index](../../tracks/careops_core_domain_abstractions_20261020/index.md). Current A2.3 focused tests passed 5/5, as recorded in [A2.3 evidence](../a2.3-capacity-lifecycle-20261025/README.md). A machine-readable command/result index is in [the phase result](../../../.artifacts/a2-phase-review-20261025/result.json); `git diff --check` output is [here](../../../.artifacts/a2-phase-review-20261025/diff-check.log).

## Handoff

A3.1 is next. Before implementing allocation, reconcile the shared-staff contention oracle with exact Kairos owner capability evidence and freeze allocation lease, held-work, continuation, eligibility/dispatch and interruption contracts. Keep atomic multi-resource grant claims unproven unless an exact capability is demonstrated; preserve a bounded staged-acquisition fallback. The parent track remains in progress through A3–A7.

### Tooling deviation

A one-line text-update helper was initially run with system Python 3.11.6, contrary to the repository Python 3.15.1 requirement. The same two text substitutions were reapplied using `.venv/bin/python` (3.15.1). No tests, builds or runtime checks were run with Python 3.11.6.
