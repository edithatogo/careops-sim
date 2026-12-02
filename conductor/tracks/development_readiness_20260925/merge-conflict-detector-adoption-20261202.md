# Central merge-conflict detector: scoped adoption

## Scope and source

This adoption starts from CareOps main
`b858a6fe70f3f1e69e14357242c8794470cb7ee1`. It adds
`.github/workflows/merge-conflict-reconcile.yml` and this note, and records exactly
those two paths in the existing security inventory. The parsed caller matches
repository-standards `scripts/merge_conflict_enroll.py` for the `main` default
branch. Its only repository-specific rendering change is an explanatory comment
for the existing read-only PR permission.

Both the reusable-workflow reference and `standards_revision` pin central
candidate `815472862ddc38564816363f1d7d98a9a83306dd`. Its source increment is
`521a9fdce31ffec7995f66caf545c18e4e472024`; acceptance is pending in
[repository-standards PR #270](https://github.com/edithatogo/repository-standards/pull/270).
This consumer must not merge until that exact central implementation is accepted
and its own required checks are assessed. This draft does not claim a CareOps
detector run, operational event coverage or acceptance of a merge proposal.

The user-authorized detector rollout is a separate additive CI maintenance
slice under the existing [development-readiness specification](spec.md),
[D2/D5 plan](plan.md) and [ownership contract](agent-contract.md). It does not
reopen or complete a phase, change shared Conductor status, or dispatch an MVP
scientific task. Simulation, clinical/site validity, native runtime, dependency
and release acceptance retain their existing owners and evidence requirements.

## Ownership reconciliation

Before source edits, the coordinator confirmed that this session assigns only
these two new paths to this worker. Root's other writers work in standards and
Open Social Data; its cross-repository inventory worker is read-only. No known
active session owns these new paths.

Read-only changed-file inspection of all 16 open CareOps PRs on 2026-12-02 found
neither proposed path. Existing workflow work in PRs #182, #210, #214 and #217
remains outside this patch. The existing frozen scientific PRs and their source,
pins, receipts and shared status paths are preserved.

The fresh clone's empty advisory store was not treated as proof that no other
session exists. After the coordinator reconciliation and exact-path inspection,
the worker acquired the repository's advisory claim for only these two paths,
bound four tracked ownership/context inputs, and produced a bounded 20,017-byte
local context receipt. Private lease tokens and full context stay outside the
source tree. The [single-maintainer harness](../../harness/single-maintainer.md)
governs scope checks, heartbeat, handoff and eventual commit/release; a lease is
coordination evidence, not task or integration authority.

## Caller contract

The caller grants `contents: read` and `pull-requests: read`, passes no inherited
secrets, and invokes the centrally pinned reusable workflow. The implementation
reads PR metadata and resolves the actual live target branch separately from the
PR's recorded base SHA. It checks out no CareOps PR code and executes no PR code,
tests, hooks or model inference.

Two line-local Zizmor `dangerous-triggers` annotations document the reviewed
boundaries: the PR trigger runs only the pinned central observer, and the Actions
trigger is only a wakeup with no triggering-run artifacts, code or success-based
authority. These exceptions do not grant write permissions or suppress other
workflow checks. Changes to these boundaries require renewed source review.

For eligible public inputs it can fetch exact Git objects into a bounded isolated
store and prepare at most two proposals per invocation. Native Git merging
precedes supported structural repairs. Reconstructible candidate bytes and full
tree/diff evidence remain proposals for independent consumer verification.
Semantic conflicts can produce an agent-assistance request; they do not grant
model admission, a branch writer or merge authority. Private discovery does not
enter the central public queue.

The caller's reconciliation ledger is local to one invocation. Its bounded
passes, retries and exact head/base identities do not constitute a durable global
retry budget across event runs. Caller artifacts retain the caller repository's
visibility. No patient data or operational credentials are inputs to this
adoption, and no artifact from a triggering Actions run is consumed.

| Wakeup | Intended coverage | Observation needed before claiming coverage |
|---|---|---|
| `pull_request_target` | PR lifecycle, revisions, draft state and labels, including conflicted PRs | Actual metadata-only delivery under effective GitHub policy |
| Push to `main` | A changed live target branch | Receiving-main run with exact source identity |
| Requested/completed Actions run | CI activity | A non-self wakeup; the three reconciliation workflow names are excluded |
| Daily schedule/manual dispatch | Catch-up | Bounded run and its explicit dispositions |

GitHub event policy, approval requirements and token-trigger suppression can
affect delivery. No bypass or automatic PR writer is introduced. Existing CI and
security workflows retain their files, pins, permissions and required checks.
CareOps-owned Python commands continue to use verified local CPython 3.15.1;
the external reusable implementation's runtime belongs to the separately
qualified central source.

## Validation and receiving evidence

Local preparation on 2026-12-02 used verified repo-local CPython 3.15.1. The
runtime guard passed, context integrity passed for 27 tracks and 114 milestones,
and all 420 task records passed full coverage, prerequisite and DAG checks.
The recorded Kairos `7426bd7386b5ad885f8406e13dd9323de9ed2768` and Conductor
`7a5c560a4fdf5297be58594cc37527eb12790272` submodules were initialized unchanged.
The initial context check reported their absent checkouts; initializing those
exact pins resolved that preparation failure without editing contracts.

The focused command was:

```sh
.venv/bin/python -m unittest tests.test_agent_session tests.test_python_runtime tests.test_ci_scope tests.test_ci_workflow -v
```

All 71 tests passed in 5.576 seconds with no skips. This covers existing real
session races and scope guards, runtime isolation, CI scope and required-lane
failure controls. It is scoped regression evidence, not execution of the new
GitHub detector. The retained `focused-tests.log` has SHA-256
`8b923d487116bdc85747f30a7ff15ea95c46ef0f4bcaf0776134fd3360f92653`.
That first caller matched the central renderer byte for byte with two matching
temporary pin fields. The earlier P4 update replaced both with central revision
`1e01de06358cad7b2216604b4e2607fb87d00cc3` and added the canonical renderer's two
narrow trigger annotations. The advisory check accepts only the assigned
two-file diff.

After the P4 pin and annotation update, the same 71 tests passed again with no
skips in 5.503 seconds. Context integrity and the 420-task DAG also passed again.
The retained `focused-tests-p4.log` has SHA-256
`7ecf43e61d06246f342876b9f3112b20396a1d2839392747ca56b1157fbac2b7`.
The P4 caller matches the canonical renderer byte for byte. These checks do not
replace the pending central and consumer hosted acceptance.

The earlier P5 update changed both caller fields to
`715a49c4ef8635ec35ea5c8e7fd581e4fad8f3a5`.
The worker rechecked all 16 open PR file inventories, acquired a fresh advisory
claim for the same two paths, and captured a 20,011-byte bounded context receipt.
The P5 renderer was read at its exact remote revision and its bytes matched the
local canonical renderer. The resulting caller matches `render(P5, "main")`
exactly, including its read-only permissions and two narrow trigger annotations.

The 71-test P4 receipt is reused only for the unchanged CareOps session/runtime/
CI guard scope. Before reuse, the worker checked that all tracked source,
dependencies, test configuration, schemas and fixtures outside these two owned
paths match the tested P4 checkout; the recorded submodule pins and CPython
3.15.1 runtime also match. Context and task integrity passed again before the
P5 edit. No new local test run or central execution is inferred from this reuse.
Fresh hosted central and CareOps acceptance remain required.

The earlier P6 update pinned integrated central revision
`624a504391336ba5ca68a41ff73384cbb5340cc9`.
It retains the parallel candidate-verification increment received by standards
main. A fresh claim covers only the same two owned paths; the current 16 open
PR numbers and heads still match the exact file inventories already reviewed.
The four bound coordination inputs are unchanged, and a new 20,011-byte context
receipt records this claim's base. Runtime, context integrity and all 420 task
records passed before the edit. Canonical P6 rendering, both matching pin fields,
read-only boundaries, whitespace and final scope checks passed. This update
reuses the same narrowly scoped 71-test P4 receipt after checking that its source,
fixtures, dependency and runtime identities remain unchanged; it does not
represent a fresh test run or hosted execution. Central and CareOps acceptance
are still pending.

P7 updates both fields to the current scope-section revision after the central
entry point was corrected to restore its caller's file-creation mask on every
exit while keeping private outputs protected. This final repin used a fresh
two-path claim after checking unchanged coordination inputs, current open-PR
identities and the clean worktree. The canonical renderer and static permission,
pin, scope and whitespace checks passed. The same verified CareOps source,
runtime, fixtures and submodule identities support the existing 71-test receipt;
no unchanged native gate was rerun or reclassified. Final central and consumer
hosted acceptance, then observed event delivery, remain required.

Actionlint and Zizmor were unavailable during the initial preparation. The P8
correction below supplies their exact pinned tools and executes both checks.
No unrelated native build or full scientific suite was run.
The new workflow path selects the existing CI policy's broader hosted lanes;
this local scope does not waive those checks. Existing tests, source workflows,
toolchain selectors, dependency locks and acceptance thresholds are unchanged.

## PR #222 CI correction and shared inventory coordination

The correction starts from the actual published PR head
`c6c7bf9e97640775d41eae6f5097867a6c126927`, whose tree is
`155bcdecc1ce8996b443ea49d4036ede751f7731`. It updates both central pins to the
P8 candidate in this note's scope section. Central acceptance is still pending;
this local repair does not promote an unqualified implementation.

Fresh changed-file inspection covered all 17 open CareOps PRs. Only #222 owns the
new caller and adoption note. The inventory file is also changed in #217 and the
frozen #203, #202, #201, #200, #198, #197 and #191 branches. Root, the integration
coordinator, assigned this worker only an additive inventory maintenance delta
for the two #222 paths against the current main/PR inventory. Every existing
entry is preserved; those other branches and their own additions retain their
owners and acceptance requirements. The fresh advisory claim covers exactly the
caller, this note and `.careops-security/inventory.json`; no active conflicting
claim was present. This local check does not prove absence of unrelated sessions.
A later main-inventory change requires rebuilding this union before publication.

The inventory contains 3,014 unique sorted paths, up from 3,012. Its only added
entries are the caller and this note; no entry is removed. The inventory remains
a tracked-path continuity baseline, not content/privacy approval. The scanner,
security policy and reviewed-artifact approvals are unchanged.

The exact local privacy command reproduced both hosted `inventory-mismatch`
findings before the update and reported zero afterwards:

```sh
.venv/bin/python -I .careops-security/check.py --base b858a6fe70f3f1e69e14357242c8794470cb7ee1
```

The pinned Zizmor 1.31.1 command likewise reproduced the caller's
`undocumented-permissions` finding with exit 12 before the change and passed with
exit 0 afterwards. An inline explanation states that `pull-requests: read` is
for PR metadata and head/base reconciliation. It adds no suppression and grants
no additional permission. The full workflows directory was checked:

```sh
zizmor --offline --persona pedantic --format plain .github/workflows
actionlint
.venv/bin/python -I -m unittest discover -s .careops-security -p test_check.py -v
```

Actionlint 1.7.12 passed, and all 13 existing privacy regression tests passed with
no skips. The external Zizmor installation used the unchanged hash-locked
CareOps requirement. The Actionlint release archive matched the existing shared
workflow checksum. These tools live outside the repository environment; no
repository dependency declaration or lock changed. Parsed YAML equality with
the exact remote P8 renderer passed under CareOps CPython 3.15.1 using the
existing central PyYAML 6.0.3 tooling. Both matching pins, the single reusable job,
read-only permissions and the two existing narrow trigger annotations remain.
Original failing and passing logs are retained with the local handoff. Fresh
hosted central/consumer checks and receiving-main event evidence remain required.

Before operational adoption, review the final qualified pin in both fields and
the exact three-file diff with its two-entry inventory delta, observe receiving-main execution, and retain the
original bounded artifact with caller/central source, run, attempt and event
identities. Candidate evidence must bind the repository, PR, exact head and live
base while independent verification and write authority remain false. Configured
events alone are not execution evidence. Rollback is removal of this caller
through the normal scoped review; the detector writes no PR or scientific state.
