# Handoff

Updated 2026-10-22. Planning only; implementation not started.

No adoption if existing validated travel-time matrices answer the question; C++ service operations must justify extra maintenance. OSRM is an alternative to reassess only if Valhalla fails, not a second installed engine.

Prerequisites and ownership are explicit in metadata/spec; value decision remains pending. Planning evidence: [review](../../robust-dependencies-review.md). No runtime/pin/service/deployment change.

## R50 inventory attempt — 29 October 2026

- Chat `01a1833d-16eb-72f0-aafd-5287ab651dc8`; isolated R50 worktree; base `2ec0d03fcdcbe4b88acbf227a2912e4a7ca54a76`. This attempt owns this handoff only; runtime paths and shared registry remain unclaimed. No native scope.
- Kairos Track 93 reports phases 0–2 accepted in its handoff and phase 2 closeout. PR #304 merged as `5692e6a9ee866131262d60103a84e2544dc51e4a`; PR check rollup reports Rust and Python checks successful, with conditional skips. The rollup is PR-head evidence, not proof of checks on the merge commit. Retain exact-head/raw evidence verification as an open gate.
- Parent `crates/careops-ed/src/api_runner.rs` contains the handwritten `compute_sha256_hex`, used for input manifests, composite fixtures and Arrow exports. Existing empty and abc vector tests are present but do not alone establish all required acceptance oracles.
- Parent workspace pins `sha2 = 0.11.1`; `careops-ed` does not declare it, while `careops-ed-cli` does. The upstream report describes 0.10.8/0.10.9, so parent version, features, licence, security, MSRV and cost need independent qualification. No dependency or digest-format change is accepted here.
- Next: reconcile current ED/API writer and integrator ownership, verify the immutable upstream receipt and its raw checks, then bind a narrow R50 packet and record the value decision. R50–R52 remain pending; no pin update or migration has been performed.

## R50 baseline qualification — 29 October 2026

- The owned branch includes independent digest-vector tests at commit `73d71ca4308f88d9bc9bca76c0ac394071a0d034`. On Rust 1.99.1, `cargo test --locked -p careops-ed --test sha2_contract` passed 3 tests with the pinned submodule; it covers standard vectors, seven block-boundary and multiblock inputs and one-bit changes at every byte of a 128-byte input. This does not test old-format rejection or full high-tick-bit propagation.
- SHA-256 inputs: `api_runner.rs` `20df3c447f9bc926b68e3b420b8508f324482f2286c7ede197b47216bb0560aa`; `sha2_contract.rs` `8ae8d3aaf6b6baf5442d30b02e7554970c5afc7ed98d7988e6fdaed3d709095c`; `Cargo.lock` `f0900a0b1b9704c1c2d971947442e7fe68d0f22e15625f5c106e99e18f1cc882`. The captured focused test log has SHA-256 `6e25292f58be6edaa174abc9af860db8209321cdebbc51735202007d065aa368`.
- An isolated candidate using sha2 0.11.1 matched 12 independent hashlib vectors. The crate declares Rust 1.88 and MIT OR Apache-2.0; the parent lock security audit dated 28 October found no advisory or informational warnings. A three-pair scratch throughput sample suggested an improvement, but is not representative acceptance evidence and had a large candidate outlier.
- No go decision yet: record frozen build, binary, memory and latency budgets and measure representative application workloads, verify exact upstream receipts and feature closure, and obtain the phase review. Do not interpret the scratch candidate or the local focused tests as acceptance.

## Invalid digest baseline — 29 October 2026

- An independent executable linked to the locally built `careops-ed` library at parent `45f09ff487299573910e76eb41b00ee49efd5e72` wrote a syntactically valid synthetic run document whose `input_sha256` was `not-a-digest`. `inspect_artifact` returned `Complete`; the contract assertion expecting rejection failed (exit 101). Raw negative log SHA-256 `3a0c2318fab56c43619cd82242c9aa62414c49d5b1c1f02b66a7c70327d3083d`.
- This demonstrates missing digest-format validation, not verification of content integrity: the inspected document does not itself provide the original input bytes. The R51/R52 contract must distinguish malformed digest rejection from recomputation against independently available input and preserve compatibility for historical artifacts. No repair or acceptance is claimed.

## Frozen candidate review budgets — 29 October 2026

These thresholds apply to the proposed dependency replacement and were fixed before changing `compute_sha256_hex`; they are not measured results or phase acceptance. Compare the unchanged baseline and candidate with the same Rust toolchain, target, locked dependency closure, profile and inputs; record machine load and repeat interleaved samples. If a threshold fails or is unmeasurable, do not adopt without a reviewed documented decision.

- Correctness: all existing independent vectors, the full-width manifest input test, malformed-digest and affected API/consumer compatibility tests pass; retain the same 64-character lowercase digest and existing input bytes.
- Runtime: for each 128-byte, 4-KiB and 1-MiB digest sample, candidate median per digest is at most 110% of baseline plus 50 ns; for the nominal ED input and a representative larger batch or export, end-to-end median is at most 110% of baseline plus 1 ms. Five interleaved samples per case and exact output parity are required; report all samples, not only the median.
- Costs: clean release build wall time is at most baseline plus 10% and 2 seconds, release CLI binary size at most baseline plus 5% and 128 KiB, and representative run peak RSS at most baseline plus 10% and 1 MiB. Compare isolated target directories without interrupting other work. These are bounded screening thresholds, not claims that all changes below them are acceptable.
- Maintenance: demonstrate a net reduction of at least 40 production lines after counting the replacement, wrappers and any migrations; retain independent tests. New direct dependency declaration must resolve to the existing pinned sha2 0.11.1 closure or receive a separate exact-closure/security review.
- Existing scratch timing overlapped a full-history scan and used a standalone lock, so it is exploratory only. Capture raw logs, exact commits, input hashes, dependency graph and toolchain for the acceptance comparison.

## Exact upstream prerequisite readback — 29 October 2026

- Kairos Track 93 reports phases 0–2 accepted, and merge commit `5692e6a9ee866131262d60103a84e2544dc51e4a` is the exact head of [hosted Rust run 40063527455](https://github.com/edithatogo/kairos/actions/runs/40063527455/job/120781907772). Job conclusion was success. Its all-features nextest summary reports 683 passed and zero skipped, including Track 93 NIST vectors, multiblock, checkpoint integrity and legacy pseudo-hash rejection. Raw job log SHA-256 `e019f516c1103595116fade436d78346a0a5fb77bf9e4aef2218b283e8c8137c`. This corrects the earlier note that only PR-head evidence was available.
- That upstream job used sha2 0.10.9. Parent `cargo tree --locked -p careops-ed-cli -i sha2 -e features` resolves sha2 0.11.1 with `default`, `alloc` and `oid`; it is already a CLI dependency, but not yet an ED dependency. Parent-specific correctness, cost and security qualification still apply; no parent pin is implied.

## Application candidate evidence — 29 October 2026

- An uncommitted experimental export of parent `d5a6300ac2fdf3bc10eea39ea55654c15638fcbb` and pinned Kairos `44261eb5cf8275f132f63a3396903d116d701dbe` replaced the handwritten digest with sha2 0.11.1 and declared it for `careops-ed`. The actual application candidate passed five focused digest contract tests, 19 public API tests and five downstream consumer tests on Rust 1.99.1/macOS ARM. These tests include the full-width input and malformed-digest behavior; no hosted or other-platform claim follows.
- Comparing parsed lockfiles showed no package additions, removals or version changes; only the `careops-ed` package gained an edge to sha2. Its feature tree resolves `default`, `alloc`, `oid`; cached `cargo audit --no-fetch` reported zero vulnerabilities and warnings, but its database timestamp was unavailable. The digest function fell from 74 to 9 production lines before counting other changed lines. Candidate source SHA-256 `ff908d7fb422de4f6dc8953f58c160b9828497e19bb2c77f845f8ae60e7f60d5`; candidate lock SHA-256 `45b033f912a9dcfb91e4fffba548dd60fc2b35246ea28e53bee06fb744434478`.
- This is a qualification candidate, not source integration or adoption. Compare representative runtime, release build, size and peak memory against the frozen budgets under suitable load; validate supported platforms, exact current security data and phase review before acceptance.

## Exploratory application cost and parity — 29 October 2026

- Release binaries built from isolated baseline and candidate exports of `d5a6300ac2fdf3bc10eea39ea55654c15638fcbb`, with the same Rust 1.99.1, pinned Kairos and two build jobs. Both binaries were 1,328,720 bytes. One clean build each took 46.89 and 29.84 seconds respectively. Machine load was high and sequential, so these wall times do not satisfy the clean-build acceptance comparison.
- Five interleaved CLI runs per version using the nominal scenario had one identical stdout SHA-256 across all ten outputs; median process times were 5.499 ms baseline and 5.978 ms candidate. Five interleaved 32-replication, two-worker batches per version had the same canonical output hash after removing only `completed_at_epoch_ms`; median process times were 12.485 ms baseline and 11.405 ms candidate. The preliminary nominal RSS samples were 2,441,216 and 2,424,832 bytes. These contested, single-machine samples are exploratory, not acceptance proof.
- Raw nominal timing data SHA-256 `3cff0441d933609b6c669a2c127807de90ff4dbec9bfb95bdb0cdc33b6d820d9`; raw batch timing data SHA-256 `e73569d1042548733b1ea86139e3289ecd201ceb68b7590724998ad49e9fe782`. Candidate mutation control changed the hashed input, causing four digest tests to fail; the original candidate was restored and all five contract tests passed.
- No adoption or phase closure follows. Repeat the cost comparison under suitable load, assess supported hosts and review source and exact security evidence.

## Resumed R50 ownership — 29 October 2026

Chat `01a1833d-16eb-72f0-aafd-5287ab651dc8` resumes its committed sha2 evidence in the managed `careops-foundation-resume` worktree at base `484e0bc`. Initial claim covers this handoff, metadata and the human registry; no native scope or upstream writes. Prior R50 evidence above is preserved from commit `6bf3503`; it remains qualification evidence, not phase acceptance. Next operation is exact-source prerequisite, dependency and cost qualification before a reviewed R51 replacement packet.

The recovered checkout requires strict-default hook registration before its first commit. The previous privacy chat cannot be resumed because its saved rollout is missing; no other active CareOps writing chat or hook-registration process was found. This chat owns a bounded additive registration of this checkout only, preserving the shared guard/dispatcher/hook bytes and all existing registrations. No historical disposition is requested.

## R50.1 current-source verification — 29 October 2026

- Verified upstream prerequisite: Kairos Track 93 Phase 2 at immutable merge `5692e6a9ee866131262d60103a84e2544dc51e4a`, with the exact-head hosted result and raw log hash recorded above. This is a bounded prerequisite receipt, not parent acceptance or a parent pin update.
- Current parent base `be04f9f` retains the handwritten standard SHA-256 implementation in `crates/careops-ed/src/api_runner.rs`. Retained consumers are run/input manifests there, composite fixture manifests in `composite_fixture.rs`, and Arrow export manifests in `arrow_export.rs`. No parent `sha256_simple` replacement target exists; the obsolete upstream pseudo-format remains outside this packet. Noncryptographic identity/RNG code is excluded. R50.1 is complete; no production source or Cargo edge has been replaced.
- At that base, Rust 1.99.1/macOS ARM with Kairos pin `44261eb5cf8275f132f63a3396903d116d701dbe`: `CARGO_BUILD_JOBS=1 cargo test --offline --locked -p careops-ed --test sha2_contract --test e31_public_api_tests --test e43_downstream_consumer` exited 0, 3+19+5 tests passed, none ignored or filtered. Raw log SHA-256 `948103021933504eef325b582e24764c0ea559ca56b1044763e0ce1cf26997e9`. This is baseline correctness evidence, not candidate integration or a performance measurement.
- `cargo audit --json --file Cargo.lock` exited 0 after refreshing the database: 1,381 advisories at commit `40f5be6fb12ed93fc591bf4ab23b7d793b3f2239`, updated 28 October 2026. Zero vulnerabilities and no warnings; raw JSON SHA-256 `07c9a9e54e849b6c64c0fd39484c9fff873b2edf2691992fd9e6b2641ecdfc5a`. `sha2 0.11.1` is already in the parent CLI lock, declares Rust 1.88 and MIT OR Apache-2.0. The parent compiler floor remains 1.99.
- R50.2 remains open: the archived candidate costs are exploratory and the host remains contended. The frozen budgets are unchanged. Obtain representative current-source build/runtime/memory measurements and review the value decision before R50.3 closes or R51 begins. R51/R52, supported-host validation and release gates remain unchecked.

## Restored full-width baseline contract — 29 October 2026

Restored the independently authored `run_manifest_hashes_full_width_horizon_input` test from this chat's earlier R50 branch into the recovered lane. Python 3.15.1 `hashlib` independently rechecked both hardcoded vectors for input horizons `2^63` and `2^63+1`; the actual simulation horizon is bounded to 20 ticks. The exact Rust test ran on parent `5631b3a` plus this test: `cargo test --offline --locked -p careops-ed --test sha2_contract run_manifest_hashes_full_width_horizon_input -- --exact`, one passed, three filtered out, exit 0. Raw log SHA-256 `3162f170afb7991c1c3d0d9625af92249e1b8f877413002ae4c26ab3d1c62088`. No production source, format version, RNG identity or dependency declaration changed. This restores baseline coverage; R50.2 costs/value decision and later phases remain open.
