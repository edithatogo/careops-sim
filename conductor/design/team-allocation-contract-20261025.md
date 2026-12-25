# Team allocation and interruption contract for CareOps A3

Status: coordinator-reviewed parent contract for A3.1 at careops-sim's recorded Kairos pin. This freezes CareOps behavior against the observed pinned interface; it is not a Kairos maintainer signature, stable-API approval, release qualification, or proof that a composite allocator already exists.

## Ownership and evidence boundary

Kairos owns neutral resource request/lease mechanics, event ordering and timed-work interruption. CareOps owns the logical allocation operation, team composition, observed eligibility, clinical dispatch choice, partial-acquisition compensation and service-level interruption semantics. Kairos receives one-resource requests and domain commands; it does not receive clinical eligibility or staffing policy.

The parent pin is `44261eb5cf8275f132f63a3396903d116d701dbe`. The pin contains the internally accepted Q4 experimental development source at `b6671d75b77e2e98f4cd63dd6a73d7472c00ceb7` (verified as an ancestor), plus later commits. Q3 timed-work and Q4 callback contracts remain experimental/development scope. Q5.1 source evidence explicitly states that Kairos has no AllOf API or atomic multi-resource claims. Current pinned source readback confirms `FlowAcquireCommand` names one `ResourceId`; `WorkSpec` associates at most one `RequestId`; each callback batch is preflighted and admitted/rejected as a command vector, after which each acquired request is dispatched as its own event. Atomic command admission therefore does not mean atomic resource grant.

A0.2's experiment-lifecycle gate is accepted at the parent A0 review. This permits this contract and later A3 work; it does not prove multi-resource allocation.

## Logical operation and claims

A CareOps allocation operation has a stable domain `operation_id`, an attempt generation, the requested set of uniquely keyed resource claims, an absolute acquisition deadline, a deterministic acquisition order, and observed child request/lease states. ECS entity IDs, request IDs and lease IDs remain runtime handles, not longitudinal operation identity.

A claim represents one unit of one resource. Where a team requires repeated units of the same resource, each unit has a distinct stable claim key and ordinal. A request is submitted for only one resource. One Kairos `WorkId` is not reused across multiple claims; if timed claim work is required, each request has its own child work/context and the CareOps operation coordinates them.

Operation states are `Pending`, `Acquiring`, `PartiallyGranted`, `Granted`, `RollingBack`, `Interrupting`, `Interrupted`, and terminal `Completed`, `Cancelled`, `Expired`, or `Failed`. `Granted` is derived only after every required claim has an observed active lease. A callback receipt or accepted batch is not a grant. `PartiallyGranted` explicitly records held resources and is never exposed as full team eligibility.

## Acquisition and compensation

There is no qualified all-or-none multi-resource grant in the pinned Kairos interface. A3.2 may implement only a clearly labelled staged composite-team approximation unless a separate exact-revision upstream capability receipt proves otherwise.

The staged fallback orders the complete claim set by a unique stable CareOps claim key (resource identity plus unit ordinal), then submits one request at a time in that total order. Every acquired lease is recorded before the next claim is submitted. The operation-level deadline applies across the complete acquisition, including later claims; a per-request first-grant deadline does not substitute for it. Priority/dispatch policy is calculated separately from acquisition order.

On timeout, cancellation, rejection, owner loss or other partial failure, the operation stops submitting claims, cancels all pending requests, and releases acquired leases in reverse acquisition order. These are explicit scheduler commands, not automatic rollback. The operation remains `RollingBack` until the resulting terminal request/lease events confirm that all held claims have been released. A retry uses a new attempt generation; events from earlier generations are stale no-ops. The bounded fallback must expose partial holding and timeout/rollback latency, and test deterministic contention, expiry, cancellation, rollback and starvation policy. Sorted acquisition prevents circular wait between conforming operations but does not guarantee prompt grants or eliminate starvation; the chosen fairness/timeout policy must be explicit.

AllOf/AnyOf-style joins can observe a set of outcomes but cannot grant the set atomically. A callback batch may atomically admit or reject commands, but each accepted acquisition still follows its own resource/event lifecycle.

## Eligibility and dispatch

Eligibility is a pure query over an identified observed capacity snapshot, its revision/tick, and explicit capabilities, schedule and lifecycle state. It does not reserve or mutate capacity. Only observed eligible state may enter policy/dispatch inputs; future outcomes are unavailable. If the relevant observed revision changes before dispatch, eligibility is recomputed. The domain policy returns a dispatch decision/priority; the neutral allocator only submits the resulting one-resource requests. Urgency, target clocks, priority, preemption eligibility, and resource acquisition order remain distinct inputs.

Callbacks use only the pinned restricted observation and command surfaces. No callback may mutate the world or call arbitration recursively. A stale/invalid callback batch rejects as a whole at admission; this still does not turn the later resource grants into a transaction.

## Interruption and continuation

Kairos Q3 `Suspend`, `Abort`, and `Restart` apply to a timed holder on one resource request. Suspend preserves useful progress and remaining duration; Restart begins the stored duration under its registered reset contract; Abort is terminal. Manual/untimed claims are not preemptible. The domain chooses a strategy explicitly; no strategy follows from urgency alone.

A member-level preemption cannot leave a logical team silently usable. The composite adapter enters `Interrupting` on the first child interruption, prevents further service progress/dispatch for that operation, cancels pending sibling claims, and explicitly releases active sibling leases. It exposes `Interrupted` only after every claim has reached the operation's defined safe boundary and no lease remains held. Resume/restart requires a fresh complete staged acquisition and a policy-authorized continuation; stale child events are fenced by attempt generation. Until A3.2 demonstrates this barrier against actual scheduler ties, composite requests are non-preemptible by default. Standalone one-resource timed work may use the separately qualified Q3 behavior.

## Required A3.2 negative controls and limits

A3.2 must exercise two competing composite requests and shared staff contention; timeout/grant at the same tick in both insertion orders; failure after a partial grant; cancel and owner loss during acquisition; expiry; reverse-order rollback and conservation after every event; stale prior-attempt callbacks; starvation/fairness; and interruption while claims have mixed active/pending states. It must prove that no operation reports `Granted`, advances service, or resumes until all required claims are simultaneously observed active. If the existing pinned callbacks/events cannot enforce the interruption and rollback barriers without an upstream change, stop and return the smallest missing capability; do not infer atomicity or modify Kairos under this parent contract.

This contract does not implement A3.2, staff calendars/breaks/handover/on-call latency (A3.3), clinical eligibility, timezone policy, portable checkpointing, stable public API, release or operational acceptance.
