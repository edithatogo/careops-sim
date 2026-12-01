# A3.3 — synthetic staff availability and safe handover

The raw logs listed below were local run artifacts and are absent from this checkout.
Their recorded paths, results and digests are retained.

Status: coordinator accepted for bounded synthetic implementation at CareOps
commit `3217936fe9fc308048b689418f73c99a655d90aa`, on parent base
`b2f1fed1ebbb99ce1c024848252147aa894bc1ea`, with Kairos pinned at
`44261eb5cf8275f132f63a3396903d116d701dbe`. This does not accept clinical,
operational, release or timezone-local-calendar behavior. A3.4 remains the whole
A3 phase review gate.

## Frozen contract and behavior

The bound A3.3 packet uses absolute simulation ticks and half-open `start,end)`
intervals. Staff units have stable synthetic IDs, opaque capability sets, explicit
schedule windows, explicit breaks and a response latency applied from each window
start. Missing coverage is unavailable. Local time resolution, recurrence rules,
clinical eligibility, urgency and automatic preemption are outside this contract.

A staff assignment must fit inside one schedule window, avoid breaks, satisfy
requested capabilities and not overlap another assignment for that staff unit.
The assignment ledger validates before mutation. Handover validates a different
eligible replacement and its remaining interval before atomically splitting the
same task at the handover tick; failure leaves the original booking intact.
Escort retention and a non-interruptible procedure end are explicit assignment
barriers. Release before either barrier is rejected, and interruption reports a
defer tick until the protected phase ends. The caller remains responsible for
clinical policy and for acting on the returned decision.

## Exact-head verification

Checks ran after commit `3217936fe9fc308048b689418f73c99a655d90aa`, using Rust
and Cargo 1.99.1 and the recorded Kairos parent pin.

| Command | Result | Evidence |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core --test staff_availability_tests --target-dir .artifacts/a3.3-staff-availability/target` | 10 passed, 0 failed/ignored | [focused log (`.artifacts/a3.3-staff-availability/focused-tests.log`), SHA-256 `3ed0639eaa6fc6444e0c374c9183ae81cd094cd817bd0768802cdb46500fd1b8` |
| `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a3.3-staff-availability/target` | 319 passed, 0 failed/ignored across 46 result groups | core and ED log (`.artifacts/a3.3-staff-availability/core-ed-tests.log`), SHA-256 `457e823e413fa0c2a2ae81b0281b8aa6ce05e6acc0d94fec7bb2d231586603d6` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/staffing.rs crates/careops-core/src/lib.rs crates/careops-core/tests/staff_availability_tests.rs` | exit 0 | Executed at the exact head |
| `git diff --check` | exit 0 | Executed at the exact head |

Focused cases cover explicit interval boundaries, breaks, response latency and
overflow, overlap rejection with no partial assignment, adjacent assignments,
failed and successful handover, escort retention, interruption deferral, and
invalid ranges. Source hashes at the tested head: `staffing.rs`
`a9086cd577e8ac14cbc6b33a8166bd01f84ab5b771fd874c22615eb3f392f7a8`, `lib.rs`
`621e0ac181e862302680bea7f30ee4f4f050f2113bab979be02d692993d20f59`, and
`staff_availability_tests.rs`
`85a42762d64a0c599cc72e6b57322849dd172ff536e790066577597d24416f1d`.
No Cargo dependency, ED schema/default, Kairos source or pin changed.

## Limits and process notes

The acceptance packet `A3.3.staff-availability-20261025` was bound and
`tools/tasks.py packet-check` returned no errors at base `b2f1fed`. Tests were
added in the same implementation edit rather than first run as a red suite; one
early fixture run then failed because its replacement staff schedule began too
late, and that fixture was corrected before the exact-head passing runs above.
This process deviation is retained rather than represented as test-first proof.

The repository-wide `tools/context.py check` still reports seven missing ignored
log files linked by previously accepted A1/A2 evidence in this clean worktree.
Those unrelated historical artifacts were not reconstructed or edited here.
The MVP recipe set ends at E2.4 and has no A3.3 leaf; the direct A3.3 packet was
validated by the plan-derived task packet checker and the existing single-writer
harness. The work demonstrates deterministic synthetic core behavior only.

## A3.4 phase-review follow-up

The implementation was corrected at commit `2ef2f4d7754a34399f8ff0b3acb3fb9307343edf`
to retain elapsed assignment intervals after release, so later retroactive
claims cannot overlap released work. Handover now filters protections whose
exclusive end has already passed. At final phase-review head
`0bdcba83d307e5df71a037ab8598fe355c6641f2`, the focused staff suite passed
12/12 and integrated core/ED tests passed 322/322 across 46 result groups. The
exact final logs and hashes are in [A3.4 review evidence](../a3-phase-review-20261025/README.md).
