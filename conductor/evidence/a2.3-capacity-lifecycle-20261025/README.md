# A2.3 capacity lifecycle implementation — 25 October 2026

The [public source record](../kairos-gpu-atomicity-20261201/public-projection.json) lists the SHA-256 hashes of the original run logs and command receipts. The files are retained with the local source checkpoint.

## Decision and scope

A2.3 implements explicit per-resource calendar intervals in `careops-core`. Windows are half-open absolute ticks; only explicit `Open` calendar coverage can make an already-Open, capability-matching resource eligible for new work. Closed maintenance/closure and Unknown intervals block new work. Gaps and missing schedules are Unknown. Queries do not mutate snapshot state, so Occupied and Reserved resources remain as recorded during closures, and Cleaning or Unavailable resources remain ineligible even when a schedule is Open. Demand remains outside capacity state.

The adapter boundary accepts UTC minute plus an explicit offset and performs checked arithmetic for local display. It retains the absolute UTC minute and does not resolve local times or add timezone database/policy behavior. Multiple non-overlapping windows for one resource are valid; duplicate/overlapping spans are rejected. This resolves the packet shorthand “duplicate resource schedules/IDs” consistently with its per-resource interval contract.

## Verification

Executed in `${PRIVATE_HOME}/.codex/worktrees/a13-policy-clocks/careops-sim`, source base `a3e0677e87e22babb0272a6a6f00956885c4ae99`, Rust 1.99.1. The reviewed packet input hashes were validated at dispatch; the code input `capacity.rs` was then intentionally extended as an output path.

| Command | Result | Evidence |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core --test capacity_lifecycle_tests --target-dir .artifacts/a2.3-capacity-lifecycle/target` | PASS; 5 focused tests | `.artifacts/a2.3-capacity-lifecycle/focused-tests.log`, SHA-256 `4a7673e5d9a28dd8406507e24e104d4f61e235ec8a8752b57abe6f87e9d2208c` |
| `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a2.3-capacity-lifecycle/target` | PASS; 298 passed, 0 failed/ignored across 45 suite result rows | `.artifacts/a2.3-capacity-lifecycle/package-test.log`, SHA-256 `4730cd88169d52f444818e77fcad0ee4b79c542b8aff7366d0535beb8b08a322` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/capacity.rs crates/careops-core/tests/capacity_lifecycle_tests.rs` | PASS | Command receipt in `.artifacts/a2.3-capacity-lifecycle/result.json` |
| `git diff --check` | PASS | Command receipt in `.artifacts/a2.3-capacity-lifecycle/result.json` |

A2.1 calendar examples are executed through the production `ExplicitOffsetInstant::local_minute` conversion, including spring-gap and repeated-fall-minute UTC distinction. Lifecycle fixture cases cover boundary ticks, closure while Occupied, maintenance, Cleaning, gaps, missing coverage, separate zero demand/unavailable capacity, invalid intervals, overlap, and missing reasons.

No ED schema/default, Kairos source/pin, timezone database, allocator, scheduler mutation, or staff-claim behavior changed. A2.3 implementation is not phase A2 acceptance; A2.4 review remains open.
