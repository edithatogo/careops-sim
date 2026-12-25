# A3.1 team allocation contract — 25 October 2026

The original run logs and command receipts under `.artifacts/` are retained with the local source checkpoint.

## Decision

A3.1 freezes the CareOps team-allocation boundary against the pinned Kairos development source. Kairos offers one-resource requests, per-request timed interruption and restricted callback command batches; it does not provide an all-or-none multi-resource grant. The chosen bounded implementation direction for A3.2 is staged single-resource acquisition with explicit partial-state visibility, a whole-operation deadline, cancellation and reverse-order release compensation. CareOps will expose a team as granted only after every required claim is observed active. This is a parent coordinator contract, not a Kairos maintainer signature or stable API/release approval.

A0.2's experiment-lifecycle prerequisite is accepted in the parent [A0 review](../a0-phase-review-20261024/README.md). The [allocation contract](../../design/team-allocation-contract-20261025.md) records state, sequencing, ownership, eligibility, interruption, rollback, and stop conditions for the A3.2 packet.

## Exact Kairos readback

The parent records Kairos submodule pin `44261eb5cf8275f132f63a3396903d116d701dbe`. `b6671d75b77e2e98f4cd63dd6a73d7472c00ceb7`, the internally accepted Q4 experimental development source, is an ancestor of that pin.

Read-only source inspection at the exact parent pin found:

- `crates/kairo-ecs-des/src/flow.rs`: `WorkSpec` has one optional `RequestId` (line 317); `FlowAcquireCommand` carries one `ResourceId` (line 522); `FlowOwnedCommand::Acquire` is a one-command variant (line 535); `FlowCommandSink` is the restricted callback batch interface (line 589); `admit_callback_batch` preflights a command vector before admission (line 3749); acquisition commands are committed into separately scheduled Flow requests/events (line 3749 onward); `FlowRuntime::acquire(resource)` accepts one resource (line 2255).
- `conductor/tracks/03-flow-des-trajectory-abm-behavior/q3-experimental-api-contract.md` specifies per-request timed `Suspend`/`Abort`/`Restart` behavior and disallows preemptible manual/untimed holders.
- `conductor/design/flow/q4-typed-continuations-v1.md` defines bounded whole-batch command admission and explicitly retains ordinary later event arbitration.
- `conductor/design/flow/q4-workflow-v1.json` requires one resource per request and explicitly excludes atomic multi-resource grant and implicit rollback.
- `conductor/design/queue/q5.1-conformance-20261004.md` and its source-verification JSON state that AllOf is a completion join and Kairos has no AllOf API or atomic multi-resource claims.

Source SHA-256 values at the pinned checkout:

| Source | SHA-256 |
|---|---|
| `libs/kairos/crates/kairo-ecs-des/src/flow.rs` | `be8c78946793de3ac93e1ad26e755df60ef65a6236db83893ba0fa303abe21cc` |
| `libs/kairos/conductor/tracks/03-flow-des-trajectory-abm-behavior/q3-experimental-api-contract.md` | `a593f30ac40127412cdb4a6b499ca7442c460dc5c3df7978e3906544cc7e2366` |
| `libs/kairos/conductor/design/flow/q4-typed-continuations-v1.md` | `3079b98f918612bf3c3ec7d332cb66ee439c5a036b430a9b7d262a6416ebdc17` |
| `libs/kairos/conductor/design/flow/q4-workflow-v1.json` | `43d0f7f06d661c8107fffcce6041bd3a3a6ef38ee30f0ffaae865aa9fdbc25bf` |
| `libs/kairos/conductor/design/queue/q5.1-conformance-20261004.md` | `ac3f4f69011b60a7e92335520914c9f1a8358d186ccf0764f2159a63deb3a715` |
| `libs/kairos/conductor/evidence/q5.1-source-verification-20261004.json` | `49306a557edfa4cc7ad0ff5940622802e6f7d9a22096cefc0782cecb8c3e14ea` |

The submodule is read-only and clean; no Kairos source or pin was changed.

## Acceptance boundary

A3.1 is accepted as a contract freeze and interface readback. A3.2 remains blocked on its own reviewed packet and executable proof of timeout/grant ties, partial failure, cancellation, expiry, rollback, safe interruption, stale completion, conservation and starvation policy. In particular, the per-request Kairos deadline does not prove a whole-operation deadline, and batch command admission does not prove atomic resource grant.
