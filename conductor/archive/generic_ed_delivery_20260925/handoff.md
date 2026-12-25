# Handoff: Generic ED library delivery

Status: E0–E8 historical receipts retained; E9 CPU/CLI repair accepted. Required native-v1 output/consumer acceptance waits on Polars R13/R14; optional G3 modes remain unqualified and do not block the CPU baseline.
Read [the plan](plan.md), [module readiness](../../module-readiness.md) and
[development audit](../../evidence/development-audit.md) before starting.

Owners: CareOps; Kairos 03/21/22/05/09/32/34/35. Respect milestone dependencies, source pins and the existing
Kairos contract/compatibility rules. Keep source changes in their owning repo.
No later clinical-domain tracks have been introduced.

## Accepted Milestone G1 Closeout Record (2026-10-16)

- **Phase E4 Review & Closeout**: ACCEPTED per [E4.4 Phase Acceptance](../../evidence/e4.4-phase-acceptance-20261016.md) and [E4.4 Phase Evidence](../../evidence/e4.4-phase-evidence-20261016.md).
- **Milestone G1 Boundary**: Headless emergency department DES/ABM simulation engine, validation taxonomy distinguishing verification from clinical validation, sensitivity/identifiability surfaces, held-out Macro/Micro evaluation, multi-day ED benchmarks (>540k steps/sec), leak-free heap soak, executable documentation (`docs/USER_GUIDE.md`), intentional error troubleshooting, and Stage 2 delivery contract qualified.
- **Manual Verification Passed**: Fresh consumer installed `target/release/careops-ed`, validated `nominal_mvp.json` and `surge_mvp.json`, executed runs, compared metrics (+2,177.8% wait inflation), and exported CSV without private data dependency or code edits.
- **Next Entry Gate**: Phase E5 (Interactive scenario dashboard, WebSocket snapshot protocols, and spatial presentation bindings).


## Historical writer assignment — 3 November 2026

Chat `01a19b9f-69e7-7353-9b75-445d5653feb4` owns this bounded parent ED CLI/Conductor
repair in `${PRIVATE_HOME}/.codex/worktrees/careops-pr194-checks/careops-sim`, branch
`codex/generic-ed-capability-qualification`, base544a1e2. Exact paths are reserved
in the advisory claim and [packet](../../execution/packets/ED.capabilities.json).
Native tenant/authentication scope: none. Kairos remains read-only at07410266;
all earlier worktree/source owners and dated assignments above are preserved.

Next: final documentation-head gates and PR198 integration review; retain
[upstream blockers](../../evidence/ed-capability-qualification-20261103/upstream-blockers.md).
No rerun/restart of accepted E5 or new upstream mechanism work is dispatched.
The old G1 receipt above is historical; native CPU/CLI verification is not
clinical/site acceptance or a new public release.

### Accepted E9 source and review — 3 November 2026

Exact source 18b6e8f passed15 applicable hosted checks plus expected main-only
attestation skip (CI41499579545). Independent reviewer ready with no remaining
findings. Review fixes: validate all backend syntax before availability; classify
a CPU mode used with the wrong command as usage2. Known unavailable modes still
exit8 before IO. Both meaningful failing controls were retained before fixes;
5 final focused tests and actual final CLI diagnostics pass.

PR198 is draft, stacked on qualified/unmerged PR197; neither is merged here.
Current CPU capability verification is not fresh G1 release or G3 acceptance.
Legacy ED columnar export replacement remains with the separate Polars owner.
Private exact command/output/ownership receipts are retained outside Git.


## Reconciled ownership and next operation — 3 November 2026

The earlier writer assignment above is history. Chat
`01a19b9f-69e7-7353-9b75-445d5653feb4` owns only this documentation reconciliation
in `${PRIVATE_HOME}/.codex/worktrees/generic-ed-reconcile-20261103/careops-sim`,
branch `codex/generic-ed-reconciliation-20261103`, base `8c5166a`.
The original Polars worktree, dirty reader sources, environment and claim remain
with their existing owner. No native tenant/authentication scope applies.

Next operation: consume the existing [Polars R13/R14](../polars_data_processing_20261022/plan.md)
acceptance handoff ([PR199](https://github.com/edithatogo/careops-sim/pull/199)), then
verify current integrated run/compare/export and remaining required v1 gates.
Do not restart E5, implement optional backends, or duplicate Polars work to close
Generic ED. [Reconciliation](handoff.md#current-reconciliation-and-archive-decision) records why archive is
pending. PR198 final documentation head `19fe920` was read back with15 successes
and one expected main-only skip; this is source qualification, not a merge or
current native-v1 reacceptance. Existing main/integration owners retain their scope.

## Current reconciliation and archive decision

Generic ED's E9 CPU/CLI repair is accepted. The track awaits required native-v1
output/consumer acceptance from the existing Polars R13/R14 owner; it is not yet
eligible for archive. No task checkbox, requirement, tolerance or acceptance gate
is changed by this reconciliation.

## Review findings and applied fixes

- Status incorrectly treated optional G3 profiles as a reason to keep the CPU
  baseline open. The existing delivery contract already puts presentation, Metal,
  PDES and distributed execution after v1. Registry, index, metadata, plan,
  handoff and evidence narrative now distinguish those optional profiles from
  required native-v1 completion. No backend implementation is dispatched.
- Native ED export was assigned to stale PR191 references. The active dependency
  is [Polars R13/R14](../polars_data_processing_20261022/plan.md),
  [PR199](https://github.com/edithatogo/careops-sim/pull/199).
  Library output `f6297fd`, reader CI `ae20548` and callable CLI core `acf217b`
  are local prerequisites; the main/default CLI and consumers still await cutover.
  They do not establish the required end-to-end native-v1 run/compare/export.
- The old handoff named a checkout/branch that now belongs to Polars. A new
  explicit isolated reconciliation assignment preserves that work and its claim.
- Old E4 PASS labels are dated evidence, not current release certification.
  This qualification is now explicit beside the test matrix.

## Evidence reused and verification boundary

E9 source `18b6e8fff3f28a3034d7fe6b4f1405be1f555928` retains its42 native CPU/API/
batch/export controls,766 Python checks, actual CPU walkthrough and independent
review. Those commands were not rerun for prose changes. The unchanged E9 phase
receipt and backend source readback retain their original source hashes.

A fresh GitHub read of [PR198](https://github.com/edithatogo/careops-sim/pull/198)
at `19fe9204616d098238de906b115dfc84caecf4ce` found15 successful checks and the
expected main-only attestation skip. It remains draft/open on PR197. There is no
cancelled context check to repair on that head. No PR is marked ready or merged
by this reconciliation, and hosted results are not attributed to this new diff.

## Completion and archive decision

Required next action: consume the original Polars R13/R14 acceptance receipt,
check the integrated current native-v1 run/compare/export path and applicable
source/package gates, then close/archive Generic ED if all required gates pass.
Reuse unchanged ED CPU receipts; do not duplicate Polars implementation or rerun
broad tests just to restate the same result. No new phase, framework, independent
human approval, hardware profile or recurring coordination job is required.

Optional E5/G3 qualification and clinical/site/operational acceptance retain their
own evidence boundaries. They do not block completion of generic CPU engineering.
Historical E0–E9 checkboxes/receipts, all runtime/data pins and other track owners
are preserved. The Polars resume state remains unchanged because this task does
not take over that lane.

## Reconciliation verification

Executed with verified repo-local Python3.15.1: `tools/tasks.py check` passes
405 tasks; focused context11 and task34 tests pass; `git diff --check` passes.
Source-only context validates25 tracks/110 milestones/2072 links, except four
links into uninitialized managed-worktree submodules. Their actual targets were
verified read-only in the original checkout at unchanged07410266/7a5c560 pins;
this is not a full initialized-worktree `context.py check` pass.

Reviewer agent `generic_ed_review` examined the eight-document diff against
base8c5166a and reports ready with no important findings. Applicable R14 dependency
means ED output/consumer acceptance, not unrelated B7/direct-FFI work as a blanket
new prerequisite. Source/runtime, task catalog, Polars resume state and immutable
E9 closeout receipt are unchanged. No native runtime tests were rerun.


Reconciliation committed at `c12214c`; privacy hook passed with zero findings.
Reviewer-requested follow-up corrects the stale specification status from proposed
to approved/in progress, matching metadata without changing any requirement.
