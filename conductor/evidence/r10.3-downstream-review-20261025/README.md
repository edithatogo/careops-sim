# R10.3 — Owner-confirmed Track 70 downstream review

**Disposition:** review complete; implementation follow-up remains in the existing R10–R14 CareOps track. This review does not install Polars, move the Kairos pin, accept statistical changes, or establish clinical/runtime acceptance.

## Owner and consumer decision

On 2026-10-25, the CareOps project owner confirmed they are the ED/birthing consumer owner for this review and directed the coordinator to proceed. The register records the CareOps coordinator as reviewer and the confirmed project-owner role as consumer owner.

- Direct dependency disposition: `proposed`. This describes the planned local ED/birthing use; it is not permission to install or evidence of adoption.
- Outcome: `implementation_track`. Existing `polars_data_processing_20261022` already owns the bounded parent work; no duplicate track is needed.
- Follow-up: R10.3 compatibility and reference-test task, then existing R11–R14 tasks.

## Observed consumers and implications

The R10.2 inventory identifies existing ED table consumers in `crates/careops-ed/src/batch_runner.rs`, `arrow_export.rs`, and `api_runner.rs`. Current statistical definitions include an unweighted average of replication mean wait and sample standard error across replications; completion rate is pooled. The export path reruns each replication to reconstruct patient traces and uses scenario identifier bytes for `input_sha256`. These are current behaviors/limitations to capture independently, not changes approved by this review.

The current parent workspace directly depends on Kairos core, types and RNG, while `careops-core` depends on Kairos DES. A source search outside `libs/kairos` found no current CareOps import of `kairo_ecs_arrow`, `polars_interop`, or Polars. Thus the registered ED table-processing work is the prospective local consumer, not an existing Polars runtime consumer. The proposed dependency remains conditional on the value gate, behavioral parity, net maintenance result and measured cost.

## Exact upstream and pin comparison

- Parent pin: `44261eb5cf8275f132f63a3396903d116d701dbe` (reviewed/retained by R3.2).
- Accepted Track 70 closeout: `5692e6a9ee866131262d60103a84e2544dc51e4a`.
- Git common ancestor: `384e8546d69f9cbf2746fcb2ab646263256e6dec`; the accepted closeout is not a descendant of the parent pin.
- Kairos current `origin/main` at review: `80063b7413a26013e265107ea462828d94a49849`. Changes after the accepted closeout add Track 70 C Data Interface and durable output modules and extra feature/dependency wiring. They are not included in the accepted closeout identity.
- Exact source checks found `kairo-ecs-rng`, `kairo-ecs-core`, `kairo-ecs-types`, and `kairo-ecs-des` package manifests at 5692; `kairo-ecs-arrow-io` and `kairo-ecs-calibration` package manifests are absent there. Kairos DES/core source has extensive deletions relative to the retained pin.

R3.2 accepted retaining 44261 and qualified only a capability-preserving candidate. Its prior rejection of a different divergent main candidate is not used as proof about 5692; instead, ancestry, package-presence checks and source/API compatibility remain to be verified directly. No parent pin or lockfile change is authorized by this review alone. The accepted 5692 commit will be tested against the current parent consumer surface before any adoption decision.

## Reproduction and source fingerprints

Review cwd: `${PRIVATE_HOME}/.codex/worktrees/a52-review-fixes/careops-sim`; parent HEAD `f69e8c889cf0d38215cc636e6ebb2f0ee7f1590d`; Rust/Cargo 1.99.1; Python 3.15.1.

- `rg -n 'kairo_ecs_arrow|polars_interop|Polars' --glob '!libs/kairos/**' .` — no CareOps runtime import found; planning/evidence references remain.
- `git -C ${PRIVATE_VOLUME}/GitHub/kairos rev-parse 5692e6a9ee866131262d60103a84e2544dc51e4a origin/main` — resolved to accepted closeout and `80063b7413a26013e265107ea462828d94a49849`.
- `git -C ${PRIVATE_VOLUME}/GitHub/kairos merge-base 44261eb5cf8275f132f63a3396903d116d701dbe 5692e6a9ee866131262d60103a84e2544dc51e4a` — `384e8546d69f9cbf2746fcb2ab646263256e6dec`; `merge-base --is-ancestor` returned 1.
- SHA-256 `Cargo.toml`: `086da0360cb5743df5bc243b993fb4c5fdd3ccbee6fe42e977770e3917e2e54e`.
- SHA-256 `crates/careops-ed/src/arrow_export.rs`: `b3a4615ae0e9a07d315e3b1027289e62cded68946bf0fed8b3106eed9b10edb9`.
- SHA-256 `crates/careops-ed/src/batch_runner.rs`: `7597c4ceeed7a12624259677e8fd789bb1bad36c48329cd08f50e311bd4cb13f`.
- SHA-256 R10.2 inventory: `861498531c92583863c1e9b423658a9d369b847a07a4fe0a99478d02345d76a8`.

## Direct compatibility probe

At CareOps parent HEAD `9ce8072c5a32d9c226f6c1967d72966202ee7492`, the candidate was checked in a reversible submodule checkout. The original pin and lockfile were restored and verified afterward.

1. `env CARGO_TARGET_DIR=.artifacts/r10.3-pin-compat-5692/target rustup run 1.99.1 cargo check --locked -p careops-ed-cli` with `libs/kairos` temporarily at `5692e6a9...` — exit 101 before compilation because the candidate requires a Cargo.lock update.
2. `env CARGO_TARGET_DIR=.artifacts/r10.3-pin-compat-5692/target rustup run 1.99.1 cargo check -p careops-ed-cli` with the lock temporarily regenerated and candidate pin selected — exit 101. Compiler errors: no `Scheduler::peek_next` method at `crates/careops-ed/src/pathway.rs:269` and `:274`.

The second command ran with Rust 1.99.1 and took 82.661 seconds. Its exact output is retained locally at `.artifacts/r10.3-pin-compat-5692/cargo-check-unlocked.log` (SHA-256 `8e861a06d0ccf85fa919c9ef7d8a0f2d14255919e595a70d34f743ab26a62e8d`); result metadata is `.artifacts/r10.3-pin-compat-5692/result-unlocked.json`. Baseline `Cargo.lock` SHA-256 before/after: `9ad9d38b8fe43a10a90a02989c1c1adf83607a90d620a64242386398e1a671f3`. Restored submodule HEAD: `44261eb5cf8275f132f63a3396903d116d701dbe`. The candidate fails a live ED API contract, so it is not an accepted compatible pin for R10.3. Do not bridge this by changing scheduler semantics in the Polars track; use an upstream capability-preserving commit or separately authorized upstream integration.

No successful compatibility build or runtime pass is claimed. The direct candidate build failed; R10.3 remains open until a compatible upstream source and consumer verification are available.

## Owner-routed dependency disposition — 2026-10-25

The compatibility failure cannot be fixed inside the CareOps Polars implementation slice or by reopening Kairos Track 70 alone. Kairos Track 70 is closed; its ownership contract excludes scheduler/core changes and cross-repository writes. Kairos Track 01 is also closed and its handoff routes future scheduler changes through a new scoped task or approved follow-up. CareOps must keep the reviewed `44261eb` pin until the Kairos integration owner provides a reviewed, immutable candidate that preserves the retained consumer capability baseline and restores the required scheduler preview API.

The accepted `5692e6a` receipt is a combined Track 70/93/94 integration on a divergent base. Its direct ED build failure (`Scheduler::peek_next` missing) and removed `kairo-ecs-arrow-io`/`kairo-ecs-calibration` package paths make a method-only CareOps workaround insufficient evidence for pin adoption. A future upstream packet needs Kairos integration coordination plus review from the scheduler/API owners and the Track 70 data owner; it must reconcile feature/lock changes, compile the CareOps ED consumer, and verify the retained pin's consumed contracts before CareOps changes the pin.

This is a specific upstream ownership dependency, not a request to alter scheduler behavior in CareOps. The passing R10.3 statistical and seeded export reference tests remain valid at the retained pin. The separate trace invocation-count oracle remains assigned to R11.1. R10.3 stays open until the upstream candidate and exact consumer build pass; R10.4 cannot close ahead of it.

## Reference oracle verification

The R10.3 parent reference tests were added in commit `31128fe` and formatting was finalized in `a63ddc5`. The final committed source was verified at parent HEAD `a63ddc57255e2151c6168a487a3a2a11f33c1ee1`; the parent pin was `44261eb5cf8275f132f63a3396903d116d701dbe`.

- Test file: `crates/careops-ed/tests/r10_tabular_reference.rs`; SHA-256 `1a453cd35ee3ae224f7318f73eb28f5c68740dc7d6ecd5f40725f352b5de6853`.
- Command: `CARGO_TARGET_DIR=.artifacts/r10.3-reference-tests/target rustup run 1.99.1 cargo test --locked -p careops-ed --test r10_tabular_reference`.
- Working directory: `${PRIVATE_HOME}/.codex/worktrees/a52-review-fixes/careops-sim`; Rust 1.99.1; exit 0; 2 passed, 0 failed.
- Final-head log: `.artifacts/r10.3-reference-tests/final-head.log`; SHA-256 `af3eeb545cd259a7263693dd47fc76aef9a1351a8e67f2f5ea4b219ff2aad8e5`.
- `rustup run 1.99.1 rustfmt --check crates/careops-ed/tests/r10_tabular_reference.rs` — exit 0.
- `Cargo.lock` SHA-256 remained `9ad9d38b8fe43a10a90a02989c1c1adf83607a90d620a64242386398e1a671f3`.

The tests lock the current unweighted mean-of-replication-means, sample standard error, and pooled completion rate, and compare each exported one-patient replication row with a seeded independent reference run. They do not count simulator invocations; the explicit invocation-count oracle remains R11.1. R10.3 is not accepted because the selected upstream commit fails the consumer API compatibility build.

Retained-pin validation was rerun at current parent HEAD `f83e04299e4c247952033ab3073757a38933a2fb` with the repository Cargo.lock unchanged (SHA-256 `9ad9d38b8fe43a10a90a02989c1c1adf83607a90d620a64242386398e1a671f3`):

- `CARGO_TARGET_DIR=.artifacts/r10.3-final-verification/target rustup run 1.99.1 cargo check --locked -p careops-ed-cli` — exit 0.
- `CARGO_TARGET_DIR=.artifacts/r10.3-final-verification/target rustup run 1.99.1 cargo test --locked -p careops-ed --test r10_tabular_reference` — exit 0; 2 passed, 0 failed. Test binary: `.artifacts/r10.3-final-verification/target/debug/deps/r10_tabular_reference-b95b240bea4b4dce`.
- `rustup run 1.99.1 rustfmt --check crates/careops-ed/tests/r10_tabular_reference.rs` — exit 0.

These checks verify the retained-pin consumer baseline and the two R10.3 reference cases. They do not make the divergent `5692e6a` candidate compatible or complete the upstream ownership dependency.

## Kairos Track 106 candidate readback — 2026-10-26

The user-approved Kairos Track 106 candidate restores the exact retained
`ScheduledEventPreview` and `Scheduler::peek_next` API shape without changing
scheduler ordering. Candidate source commit:
`3a16686e4ba1dd8e5a4fa4df558ed34653b4638d`; its registration commit is
`0ab8fd3` on branch `codex/r10-3-scheduler-preview-compat-20261025`, based on
the accepted Track 70 closeout `5692e6a9ee866131262d60103a84e2544dc51e4a`.

Validation used disposable CareOps worktree
`${PRIVATE_VOLUME}/codex-worktrees/careops-r10-3-track106-20261025` at
consumer source HEAD `f2c4f7efb709a8ac184b111688f1656051a30b39`. The submodule
was temporarily checked out at candidate `3a16686`; the working parent branch
and the user checkout remained pinned to `44261eb5cf8275f132f63a3396903d116d701dbe`.
Rust and Cargo were `1.99.1`. Consumer test source hash remained
`1a453cd35ee3ae224f7318f73eb28f5c68740dc7d6ecd5f40725f352b5de6853`.

- With the original CareOps lock hash
  `9ad9d38b8fe43a10a90a02989c1c1adf83607a90d620a64242386398e1a671f3`,
  `cargo check --locked -p careops-ed-cli` exited 101 before compilation,
  reporting that the candidate requires a lockfile update.
- `cargo check --offline -p careops-ed-cli` then passed in the disposable
  worktree and generated temporary lock hash
  `7472d4c5c4ffc9209ab44d07a94897f81d762bcaa7551ec78361568e2e11b8ad`.
- The resulting lock delta is one insertion and 21 deletions: it adds
  `kairo-ecs-core` to `kairo-ecs-state`, removes `thiserror` from `careops-ed`
  and removes the `thiserror`/`thiserror-impl` lock entries.
- With that temporary lock, `cargo check --locked --offline -p careops-ed-cli`
  passed, and `cargo test --locked --offline -p careops-ed --test r10_tabular_reference`
  passed (2 tests). The same two tests passed before the
  `--locked` rerun. `rustup run 1.99.1 rustfmt --check
  crates/careops-ed/tests/r10_tabular_reference.rs` passed.

The temporary lock and candidate gitlink are confined to the disposable test
worktree. The parent pin and lock were not adopted. R10.3 remains open pending
review of the lock/source-inventory delta, core scheduler/API/conformance owner
reviews, and the exact locked checks against an accepted integration candidate.

## Rebased Kairos Track 106 candidate readback — 2026-10-26

The review branch was rebased onto current Kairos `main` after GitHub reported
its first draft was 29 commits behind and unmergeable. The resulting API
candidate is `fbed58983e2814e8784764b84254d673c943f740`; the current PR is
[edithatogo/kairos#333](https://github.com/edithatogo/kairos/pull/333). The
branch now compares as two commits against current `main`; the single status
history conflict was resolved by retaining both the current history and Track
106 entry. Core tests, formatting, rustdoc, phase-gate, DAG, artifact and fixture
validation were rerun successfully at this candidate.

A fresh disposable consumer run used the same CareOps source HEAD and R10.3
test hash as above, with the submodule checked out to `fbed589`. The original
lock hash remained `9ad9d38b8fe43a10a90a02989c1c1adf83607a90d620a64242386398e1a671f3`;
`cargo check --locked --offline -p careops-ed-cli` exited 101 before compilation
because the lock needed updating. `cargo check --offline -p careops-ed-cli`
passed and generated lock hash
`24747479d6663d57aa4bacec437f60c652d78f07ec4c7a17883e98391ce2ffb8`.
With that candidate-only lock, `cargo check --locked --offline -p careops-ed-cli`
and `cargo test --locked --offline -p careops-ed --test r10_tabular_reference`
passed; the latter ran both reference tests. The focused `rustfmt --check` also
passed. Relative to the original lock, the generated dependency graph adds the
Kairos RNG 0.10 dependency family (including `rand`, `rand_chacha`, `rand_core`,
`rand_distr`, and `libm`), adds `kairo-ecs-core` to `kairo-ecs-state`, removes
`thiserror` from `careops-ed`, and records parallel 0.9/0.10 rand-family
versions where existing lock consumers still need 0.9.

The disposable worktree was returned to the retained submodule pin
`44261eb5cf8275f132f63a3396903d116d701dbe` and original lock hash. CareOps
production pin and lock remain unchanged. GitHub currently reports no review
requests and no checks for PR #333; repository team lookup for the CODEOWNERS
team namespace returned 404, so independent core/API/conformance owner review
is still outstanding. The rebase and consumer rerun do not satisfy that gate.


## Exact current PR head consumer confirmation — 2026-10-26

The same isolated consumer commands were rerun at the exact current Track 106
PR head `29abb88718fb1e76b7dedf81766f7d49058dc5d2`. With the retained parent
lock `9ad9d38b8fe43a10a90a02989c1c1adf83607a90d620a64242386398e1a671f3`,
`cargo check --locked --offline -p careops-ed-cli` again exited 101 before
compilation. Regenerating the disposable lock offline produced the same hash
`24747479d6663d57aa4bacec437f60c652d78f07ec4c7a17883e98391ce2ffb8`; the
locked ED CLI check and both `r10_tabular_reference` tests passed, as did the
focused Rust 1.99.1 rustfmt check. The disposable submodule and lock were then
restored to the retained pin and lock hashes.

At this readback, PR #333 has passed the corrected Conductor validation on both
Ubuntu and Windows, fixture validation, changelog policy, docs quality,
workspace/package checks and the reported CI matrix except one still-running
`R oldrel-1` setup job. Review requests remain empty. The CareOps pin and lock
remain unchanged.
