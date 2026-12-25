# A6.3 ED replication and recovery — 25 October 2026

## Accepted scope

A6.3 is accepted for a bounded synthetic ED integration test at source HEAD
`eeb6fc2bf7856b664759d39b35e5fa294e208cbe`. The test uses the existing ED batch
runner, Core seed allocator, independent pathway RNG streams and in-process
transfer book. It changes no production API, schema, dependency or Kairos source.
See [`a6_3_replication_recovery_tests.rs`](../../../crates/careops-ed/tests/a6_3_replication_recovery_tests.rs).

The test verifies:

- each of four ED replications conserves arrivals as completed plus unfinished,
  retains its index, and receives the exact Core-allocated seed;
- identical replication records and aggregate metrics with 1, 2 and 4 workers;
- stable seed allocation and unchanged same-seed ED results across intervening
  Core transfer request/offer, experiment-seed and service/routing stream work;
- progression stream draws remain unchanged by service/routing draws;
- actual cancellation after one completed replication writes a checkpoint and
  partial marker without a final result, then resumes with two workers to exactly
  match an uninterrupted baseline and removes the partial marker.

This is in-process synthetic evidence. Logical hospital boundaries do not imply
PDES partitions. The result does not qualify a production-wide scheduler, a second
domain consumer, clinical/site policy, empirical validity, operational fitness,
hosted CI, stable public API or release.

## Review and verification

The source review covered the bounded A6.3 diff and found no remaining actionable
issues after adding explicit seed-order/assignment assertions and actual Core
`TransferBook` operations to the noninterference scenario.

Final exact-head verification ran at
`eeb6fc2bf7856b664759d39b35e5fa294e208cbe` in
`${PRIVATE_HOME}/.codex/worktrees/a52-review-fixes/careops-sim`, using Rust
`1.99.1` selected by rustup:

- `rustup run 1.99.1 cargo test --locked -j 1 -p careops-ed --test a6_3_replication_recovery_tests` — 1 passed, 0 failed.
- `rustfmt --edition 2024 --config skip_children=true --check crates/careops-ed/tests/a6_3_replication_recovery_tests.rs` — passed.
- `git diff --check` — passed.
- `python3.15 tools/tasks.py check` — passed; all 387 task records and prerequisites are valid.

The workspace-wide `cargo fmt --all -- --check` reports existing formatting
changes across untouched source and test files. The new test passes its targeted
format check; unrelated files were not reformatted.

The reviewed packet was bound to source base `dd9459d672f8c64fc4666dd35f2310d338cb877b`;
packet SHA-256: `57363a79c0bb8b78dcda496c96be2548ada659ff461b0e6c01d61ae22ae8b435`.
The final test source SHA-256 is recorded with the focused log. The log is ignored
local evidence at `.artifacts/a6.3-ed-replication-recovery/focused.log`, not a
checked-in runtime artifact. Focused log SHA-256:
`1624d785939ae52e3b07aa2ab10fbf99d31913c4581951c5559d7ff20dcee2a4`.

The global context checker still reports the uninitialized pinned Conductor
submodule and missing historical A1/A2/A3 logs. These predate A6.3 and are not
runtime-test or task-DAG failures; the A6.3 source, packet and executed test are
available in this worktree.

## Phase boundary

A6.3's bounded implementation and review are complete. A6.4 remains open for the
Conductor phase review of A6.1–A6.3. A7 remains dependent on its separate B7
evidence join; fetal-to-post-birth mapping remains unmodeled.
