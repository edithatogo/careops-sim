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

## Runtime provenance and integration follow-through — 22 November 2026

The following records the starting status for this reconciliation; the later
integrated evidence and remaining gate are recorded below.

Chat `01a1ddf7-bde5-7363-b678-ce0959787c69` owns the Conductor reconciliation
in `${PRIVATE_HOME}/.codex/worktrees/careops-conductor-reconciliation/careops-sim`,
based on parent `7f99f2991aedd2d613fdff982eb43d783385ef97`. Scope is the track
layout, catalogue and recipes, resume state, dependency note and planning-tool
checks. Native tenant scope is empty. Keep earlier assignments above as history.

The staged ED source candidate remains in its separate `ed-runtime-provenance`
worktree at base `34e0121`, with no integration commit. HHS Spatial's locked
build repair is on main at `34e0121`, followed by schema v2 support at `08bfc8b`.
The candidate's staged test receipts apply to the pre-schema-v2 base. On parent
`7f99f29`, the locked HHS Spatial check and all 11 tests passed with Rust 1.99.1.
The historical [R14 receipt](../../evidence/polars-r14-qualification-20261104/README.md)
qualifies its recorded `0741026` runtime. Main currently pins `44261eb`. The
[D2.4 gate](../../evidence/d2.4-kairos-contract.json) binds `44261eb` after
[owner run 44997526290](https://github.com/edithatogo/kairos/actions/runs/44997526290)
tested that checkout on Linux x86-64 and macOS ARM64. The workflow control
commit is `63f9327`; the checked-out runtime is `44261eb`.

Next, simplify the ED source candidate in its owning checkout. Compute the
runtime fingerprint in the existing `build.rs` source walk. Use a commit label
only for a verified source-byte match and use an explicit SHA-256 identity for
other source bytes. Derive checkout identity through the existing Git pin
check. Keep the native reader's closed allowlist and part-to-manifest checks.

Replay the saved synthetic pre-fix Parquet dataset once and verify that its
recorded `0741026` label, model hash and rows survive conversion. Reuse the R132
format matrix and retain rejection tests for unknown revisions, relabelled
metadata and mixed-runtime comparison. Verify the core allocation conformance
case, native CLI, independent readers and HHS Spatial locked check and tests on
the integrated source. Use the [native output contract](../../archive/polars_data_processing_20261022/native-output-contract.md)
and qualify the ED compatibility boundary before closing Generic ED. The current
CLI parser is retained under the [dependency decision](../../dependency-rationalisation-20261113.md).


## Integrated runtime evidence and remaining gate — 22 November 2026

The synthetic ED runtime provenance repair is integrated at `5c5625a`; the
fuzz lock now resolves the same path runtime at `05fac6e`. The bounded
[ED parity receipt](../../evidence/kairos-44261eb-ed-parity-20261122/qualified-source.json)
binds 26 frozen summaries, current source and `44261eb` runtime inputs. Its
separate guard is committed at `66f181c`; the historical A7 and R14 receipts
remain unchanged and do not inherit a new acceptance. The exact-pin owner run
and both host jobs passed as recorded above.

On integrated source, the full locked ED release suite passed 383 tests, the
independent native readers passed 5 tests, and HHS Spatial's locked check and
11 contract tests passed. The top-level Python harness passed 859 tests. The
separate ED Python suite ran 127 tests and failed one required E61 upstream GPU
oracle: `44261eb` lacks the previously required
`persistent_des_error_does_not_partially_apply_events` test and persistent
session. A separate synthetic CPU-fallback probe observed an out-of-range DES
error after an earlier event changed `[10, 20]` to `[15, 20]`.

Keep the existing GPU oracle and Kairos checkout unchanged. Main integration
remains blocked until the upstream capability and exact runtime are reconciled
under an authorized source/pin decision and the complete affected gates pass.
This bounded ED parity is not GPU, renewed A7, clinical or operational acceptance.

## Kairos qualification plan — 1 December 2026

The [Kairos DES atomicity plan](plan.md#kairos-des-atomicity-follow-through)
records the backport, native owner qualification and CareOps promotion checks.
Pending decision is authorization for the upstream source change and qualified
pin advance. Local `main` contains `e84abe4`. The integration candidate
`2d6f85e` adds the HHS campus update. Its outgoing scope still needs review
against GitHub `main` before remote promotion.

Chat `01a1ddf7-bde5-7363-b678-ce0959787c69` prepared this update in
`${PRIVATE_HOME}/.codex/worktrees/careops-kairos-atomicity-plan/careops-sim`
at `2d6f85e`, scoped to this handoff and `plan.md`. Native tenant scope is empty.
The Kairos GPU owner handles any authorized backport. The CareOps integrator
owns a subsequent pin update and merge once qualification passes.

## Qualified Kairos GPU successor — 1 December 2026

The authorized [GPU backport](https://github.com/edithatogo/kairos/commit/7426bd7386b5ad885f8406e13dd9323de9ed2768)
validates all DES event targets before mutating the fallback or persistent
session. The original persistent regression and a fallback rollback regression
both passed on Linux x86-64 and macOS ARM64 in the
[exact owner run](https://github.com/edithatogo/kairos/actions/runs/46440991733). The owner workflow is
`518f47a` and tested runtime `7426bd7` with Python 3.15.1.
The [previous owner receipt](https://github.com/edithatogo/kairos/actions/runs/44997526290)
and the historical ED receipts remain tied to their original revisions.

All 40 consumed ED runtime inputs match the recorded source fingerprint.
The actual gitlink advances to `7426bd7` and the ED native v2 source
label remains `44261eb`. CareOps parity, E6.1, the broader ED suite and both
locked HHS Spatial commands must pass before merging the candidate.

## CareOps successor verification — 1 December 2026

The [successor receipt](../../evidence/kairos-gpu-atomicity-20261201/qualified-source.json)
binds CareOps `d37902f`, Kairos `7426bd7`, 26 frozen ED cases and
their native v2 manifests to the owner run. The ED suites passed, including
the unchanged E6.1 oracle, both independent native readers and core allocation
conformance. HHS Spatial passed its locked check and all 12 tests. The
reconstructed HHS fixtures are synthetic. Linux `/dev/full` remains a
hosted CareOps check.

The outgoing privacy audit against GitHub main found 81 legacy findings,
including private workstation paths, symlink entries and an unreviewed archive.
The public merge remains blocked by the privacy gate and required hosted
checks. Generic ED stays in progress.

## Public source reconciliation — 2 December 2026

CareOps checkpoints `09ba7f3` and `c8f5e23` carry the two qualified Kairos pins.
The two checkpoints preserve both owner contracts and original parity receipts.
Of the 110 protected inputs, 107 are stored as Git blobs and the saved manifest
binds the other three Parquet files. R132 reconstructs those original bytes
from the readable synthetic CSV tables before checking conversion. The benchmark
archive is retained locally. The public source record gives its original hash.

The source verifier requires both public checkpoints in its history. A single-branch
clone can retrieve the earlier public ED evidence with
`git fetch --no-recurse-submodules --no-tags origin c62d53a21d158d459f4997869ca1058719384c64`.
Use a merge commit for this integration to preserve the two source checkpoints.

[Public source record](../../evidence/kairos-gpu-atomicity-20261201/public-projection.json)

The [readable-source replay](../../evidence/kairos-gpu-atomicity-20261201/readable-source-replay.json) binds `f825762` to 26 frozen inputs, exit codes and summaries. Across 222 Parquet parts, the schema and simulated values agree. Each build records its own model-contract fingerprint. The new reader converted a saved GPU-era dataset with its original fingerprint and runtime revision.

The [security-patched replay](../../evidence/kairos-gpu-atomicity-20261201/url-source-replay.json) binds the CLI fixture correction and the `url` 2.5.9 dependency update at `520c5ec`. All 26 cases and 222 Parquet parts match the original GPU-era simulation values. The reader checks each producing model fingerprint, and the 40 runtime sources keep their `44261eb` identity. Advisory and release scans use the [reviewed Cargo inventory resolver](https://github.com/edithatogo/repository-standards/pull/262).
