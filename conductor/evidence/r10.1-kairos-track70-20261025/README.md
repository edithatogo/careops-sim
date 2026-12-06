# R10.1 — Kairos Track 70 receipt verification

**Disposition:** accepted for the R10.1 external entry gate. This verifies the immutable Track 70 closeout and its hosted checks; it does not move the CareOps Kairos pin or accept consumer compatibility, implementation, release, or clinical behavior.

## Bound source and identity

- Kairos checkout: `${PRIVATE_VOLUME}/GitHub/kairos`, branch `main`, clean when inspected.
- Fetched `origin/main`: `80063b7413a26013e265107ea462828d94a49849`.
- Accepted Track 70 closeout commit: `5692e6a9ee866131262d60103a84e2544dc51e4a`; it is a commit object and an ancestor of fetched `origin/main`.
- Kairos PR [#304](https://github.com/edithatogo/kairos/pull/304): merged 2026-10-24; PR head `f5c5e116c51f89fc51799e66438b8e7096e4d896`; merge commit `5692e6a9ee866131262d60103a84e2544dc51e4a`.
- Kairos PR [#306](https://github.com/edithatogo/kairos/pull/306): merged as `f9a19d0a30180fa4698c852e482244ea3808dcec`; reconciles the published closeout receipt to the immutable merge commit. Current `origin/main:conductor/phase-closeout.yaml` identifies Track 70 as closed at `5692...`, pushed to `origin/main`, and lists the phase validation commands.

## Exact checks

GitHub reports these 16 pull-request workflows successful on the exact PR head `f5c5e116c51f89fc51799e66438b8e7096e4d896` (each event was `pull_request`):

- `ci-core` run [40063037490](https://github.com/edithatogo/kairos/actions/runs/40063037490)
- `ci-bindings` run [40063037462](https://github.com/edithatogo/kairos/actions/runs/40063037462)
- `Validate Conductor` 40063037474; `Secret Scan` 40063037477; `Code Health` 40063037455; `CI Policy` 40063037501
- `Conformance Fixtures` 40063037452; `CI Skip Guard` 40063037480; `Changelog Policy` 40063037454; `Benchmark Smoke` 40063037465
- `Dependency Review` 40063037456; `docs` 40063037466; `Agent harness` 40063037508; `Package Dry Runs` 40063037537
- `CodeQL` 40063037475; `Docs Quality` 40063037550

The successful core run includes Rust 1.99.1 workspace/verification and WASM checks. The successful bindings run includes .NET 10/11, R, Go, Julia, Python 3.15.1, optional Gymnasium, and TypeScript/WASM binding smoke checks. The Codecov OIDC upload job in `ci-core` was skipped; it is not reported here as a passing test. The closeout lists focused Rust Arrow/FFI tests and clippy, Python binding tests, Node conformance, and Conductor phase/DAG validation. Hosted results are distinct from this CareOps consumer's tests.

## Actual dependency identity and receipt discrepancies

The accepted commit's `Cargo.lock` resolves `polars` 0.45.1, `polars-arrow` 0.45.1, `arrow-schema` 60.0.0, `sha2` 0.10.9 and `tempfile` 3.27.0. The current Kairos main manifest still declares Polars 0.45 and `polars-arrow` 0.45.1. These source/lock values are the implementation identity used here.

Two upstream prose fields disagree with durable Git evidence:

1. `qualification-receipt.md` says Polars and `polars-arrow` 0.55.2; the accepted manifest/lock resolve 0.45.1. This receipt records the source-resolved version above and does not repeat 0.55.2 as accepted implementation.
2. The Track 70 handoff names `dc35ce9b8e8f80459c55b6a711f62cba394c2e6f`; that SHA does not resolve in the fetched repository. It is not used as accepted identity. The phase-closeout reconciled by PR #306 and the merged PR #304 establish `5692...`.

Relevant Track 70 files changed on Kairos main after `5692...` (Cargo lock, phase closeout, Track 70 spec, `kairo-ecs-arrow` manifest and source). This does not invalidate the immutable historical closeout, but the later source/contract changes must be reviewed before a pin or API adoption. The current Kairos Track 70 spec calls for a separate CareOps downstream review; that review remains pending an actual ED/birthing consumer owner. The existing CareOps Polars track is the follow-up; no duplicate track is proposed.

## CareOps state and next gate

R10.1 is checked. The parent `libs/kairos` pin remains `44261eb5cf8275f132f63a3396903d116d701dbe`. The downstream handoff is registered as pending with direct-dependency disposition `undetermined`; no adoption authority follows from this receipt. R10.2 is next: inventory current ED, birthing, shared and script table paths, joins, metrics, fixtures and consumers, then record baseline traces and resource measurements. Before R10.3 changes a pin or lockfile, bind the consumer review and compatibility packet to the selected exact source and accepted contracts.

## Reproduction record

On 2026-10-25, in `${PRIVATE_VOLUME}/GitHub/kairos`:

- `git fetch --quiet origin main` — exit 0.
- `git rev-parse origin/main` — `80063b7413a26013e265107ea462828d94a49849`.
- `git cat-file -t 5692e6a9ee866131262d60103a84e2544dc51e4a` — `commit`.
- `git merge-base --is-ancestor 5692e6a9ee866131262d60103a84e2544dc51e4a origin/main` — exit 0.
- `gh pr view 304 --repo edithatogo/kairos --json state,mergedAt,mergeCommit,headRefOid,title,url` — merged; exact head/merge identities above.
- `gh run list --repo edithatogo/kairos --commit f5c5e116c51f89fc51799e66438b8e7096e4d896 --limit 30 --json databaseId,name,conclusion,headSha,event,url` — 16 PR workflows, all successful on that head.
- `gh pr view 306 --repo edithatogo/kairos --json state,mergedAt,mergeCommit,headRefOid,title,url` — merged; reconciles the published closeout receipt.
