# A3.2 — staged allocation and interruption

The raw logs listed below were local run artifacts and are absent from this checkout.
Their recorded paths, results and digests are retained.

Status: coordinator accepted at CareOps commit `b4662bfb48be335d135f5e349aaa319b5cd32875`, parent of Kairos `44261eb5cf8275f132f63a3396903d116d701dbe`. This accepts the bounded synthetic coordinator against that pinned experimental API. It does not claim atomic multi-resource grants, Kairos maintainer approval, stable API/release qualification, clinical validation or operational acceptance.

## Reviewed behavior

The implementation provides an explicit staged composite-team approximation in `careops-core::allocation`. Claims have stable `(ResourceId, unit ordinal)` order, each child request is for one resource, and the same exclusive operation deadline is applied to each pending child. Partial holds remain visible; `Granted` is set only after every child request is observed active. Cancellation, timeout, rejection, owner loss and interruption stop acquisition and reconcile explicit cancel/release acknowledgements. Active claims release in reverse claim order; successful completion uses `Releasing` until the last acknowledgement. Owner-loss lifecycle rows are reconciled as a batch to avoid duplicate commands against a despawned actor. Restart uses a fresh generation and stale prior-generation events are ignored.

The coordinator does not grant capacity itself and does not represent callback admission as an atomic grant. Priority remains independent of stable claim order. Claims are not preemptible by default; interruption is tested through a deliberately preemptible child request and reaches `Interrupted` only after pending and active siblings are cleaned up. Stable claim order prevents circular wait among conforming operations, while the absolute deadline bounds waiting. No fairness or prompt-grant guarantee is claimed.

## Verification

All commands ran from `${PRIVATE_HOME}/.codex/worktrees/a13-policy-clocks-recovery/careops-sim` on the committed head, with Rust/Cargo 1.99.1 and Kairos pinned at `44261eb5cf8275f132f63a3396903d116d701dbe`.

| Command | Result | Evidence |
| --- | --- | --- |
| `rustup run 1.99.1 cargo test --locked -p careops-core allocation::tests --target-dir .artifacts/a3.2-staged-allocation/target` | 11 passed, 0 failed, 0 ignored | focused log (`.artifacts/a3.2-staged-allocation/final-head-focused.log`), SHA-256 `de3a01bb6f8a7f8bfdcf6399b8e88b9b7b735b9bc94147fef1306afcbf40989f` |
| `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a3.2-staged-allocation/target` | 309 passed, 0 failed, 0 ignored across 45 result groups | integrated log (`.artifacts/a3.2-staged-allocation/final-head-core-ed.log`), SHA-256 `420e3e42ebd165716dd67d58f45077d538f115b9c2cdf4231eab7cce7538cfa7` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/allocation.rs crates/careops-core/src/lib.rs` | exit 0 | Executed at committed head |
| `git diff HEAD^ HEAD --check` | exit 0 | Executed at committed head |
| `rustup run 1.99.1 cargo tree --locked -p careops-core -e normal` | Kairos DES absent from normal dependencies | Readback |
| `rustup run 1.99.1 cargo tree --locked -p careops-core -e dev` | Kairos DES present as test-only dependency | Readback |

The focused cases exercise staged grants, competing operations on shared staff, deadline expiry/starvation bounds, same-tick deadline/grant insertion orders, partial rollback and per-dispatch resource conservation, cancellation/grant races without duplicate release, owner loss, mixed active/pending preemption, stale generation events, reverse-order cleanup and completion/interruption acknowledgement barriers.

## Review and limits

The diff contains only `Cargo.lock`, `crates/careops-core/Cargo.toml`, `crates/careops-core/src/lib.rs` and `crates/careops-core/src/allocation.rs`. `kairo-ecs-des` is a dev-dependency only. ED package source/schema/defaults and the Kairos submodule source and pin are unchanged. The pin was clean at review.

Two process deviations are retained. First, the initial red compile run occurred before the coordinator API existed, but several race-specific tests were added during the later reviewer gap check instead of each being run red before implementation. The final committed-head checks cover all listed behaviors. Second, Python harness CLI calls in the recovered checkout initially used system Python 3.11.6 because that checkout had no local environment; no Python test or application code ran under 3.11.6. Subsequent Python commands used the repo-local Python 3.15.1 interpreter at `.artifacts/a3.2-staged-allocation/venv/bin/python`. The initial red log has SHA-256 `67c41061e43d78789d04e9a3645092a9741f59c25c9268dac4afae501e0948fe`.

The staged fallback exposes partial holding and depends on adapters to execute commands and feed observed lifecycle events. It proves synthetic scheduler behavior only. Staff calendars, breaks, handover, escort retention and on-call latency are A3.3 work; A3.4 still must review the whole A3 phase.

## A3.4 phase-review follow-up

The whole A3 review found that owner loss before a child request handle was
bound left `Submitting`/`CancelOnSubmit` unsettled. Commit
`0bdcba83d307e5df71a037ab8598fe355c6641f2` now settles unbound child commands
when the scheduler owner is lost, preserving an existing cancellation target.
The final exact-head allocation suite passed 12/12; the combined core/ED suite
passed 322/322 across 46 result groups. See [A3.4 review evidence](../a3-phase-review-20261025/README.md).
