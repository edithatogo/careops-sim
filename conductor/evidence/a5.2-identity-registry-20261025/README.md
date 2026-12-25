# A5.2 identity registry implementation receipt

Status: **Accepted for the bounded synthetic A5.2 scope at integration HEAD `6fe71d5`; clinical, operational, public API, hosted CI and release qualification remain outside scope**.

Implementation commit: `9d6c59778c29b99ef335ec0133e1b123e078a4db`; review-evidence
correction commit: `c9e4e6d98cfa5e027dcbed2a81e8dbf478fb4b06`; both follow base
`7131c7f070fafca5f3eadd3c23f58a606f525358`. The frozen contract is
[person/episode identity](../../design/person-episode-identity-contract-20261025.md).
Machine-readable worker result and exact hashes are in the ignored local artifact
`.artifacts/a5.2-identity-registry/result.json`.

The implementation adds `careops_core::identity::PersonEpisodeRegistry`, typed
person, episode and adapter-boundary identifiers, explicit entry/birth/exit/death
accounting, independent episode lifecycle, typed directed links with cycle and
duplicate rejection, and versioned JSON snapshot validation. Accepted A5.1
relationship cases now exercise that production API. The ED integration test maps
unchanged synthetic ED patient IDs to separate Core person/episode IDs and checks
that exiting one person leaves the other person and its episode active. ED input
schema/defaults and the Kairos source and pin were not changed.

## 25 October Conductor review

Review range: `7131c7f070fafca5f3eadd3c23f58a606f525358..c9e4e6d98cfa5e027dcbed2a81e8dbf478fb4b06`.
The initial review identified evidence gaps: recovery/transfer independence was
not exercised across the existing transfer book, snapshot rejection tests did
not cover duplicate IDs, cycles or birth-accounting mismatch, and the ED adapter
test compared the same unmodified scenario run with itself. Commit `c9e4e6d`
adds independent parent/infant episode and transfer progression across snapshot
recovery, adds those invalid-snapshot cases, and replaces the tautological ED
assertions with established nominal compatibility counts and per-result ID
mapping. No production behavior defect remained in the reviewed scope.

The review found no remaining local plan, style, security or test findings for
the bounded synthetic API. Exact commands and artifacts are in
`.artifacts/a5.2-review/review-report.md` and `result.json`. This is a review in
the current coordinator task; no separate reviewer, hosted CI, stable public API,
clinical or operational qualification is claimed. Per the single-maintainer
acceptance gate, A5.2 remains unchecked until independent integration acceptance.

## Exact-head verification

At reviewed source HEAD `c9e4e6d98cfa5e027dcbed2a81e8dbf478fb4b06`:

- `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a5.2-review/exact-head-target` — exit 0; 51 test groups, 355 passed, 0 failed, 0 ignored. Log SHA-256: `f20860869d9c53e728f0fb31e71d235368ae518381a3abc13cf9ff3c09bedbb6`.
- `rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/identity.rs crates/careops-core/src/lib.rs crates/careops-core/tests/relationship_contract_tests.rs crates/careops-ed/tests/identity_adapter_tests.rs` — exit 0. Log SHA-256: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
- `git diff --check` — exit 0. Log SHA-256: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
- `.artifacts/a5.2-identity-registry/venv/bin/python tools/tasks.py check` — exit 0; 387 task records valid.
- `.artifacts/a5.2-identity-registry/venv/bin/python tools/context.py check` — seven previously recorded missing ignored A1/A2 historical logs remain; no new A5.2 link error.

Focused packet checks on the reviewed head also passed: Core relationship tests (12 passed, log SHA-256 `519764be9b748549bf77239f0d23246e2a86fa7c497307c8639f6d1d26260f47`) and ED adapter test (1 passed, log SHA-256 `a23e0212ae4e3f4b2206b2f0f754563018cb5f1a8d9cd5b86135c91df63e3e6b`). The pre-implementation red test is retained at `.artifacts/a5.2-identity-registry/tdd-red.log` (exit 101; SHA-256 `4afcc889cbe9912b0960df909fb6774fa7614fd4e26a6853b6422bbcc2e0c538`).

## 25 October integration acceptance

Fresh-context coordinator review at integration HEAD `6fe71d52fa9fcba72725480e8273c02bc7a484fa` rechecked the review-fix diff against the frozen A5.2 contract. It confirmed that explicit unlink removes only the live relationship edge while snapshot restore retains historical birth accounting; the surviving infant and episode remain active, and population conservation holds. The ED adapter regression confirms parent exit leaves the infant's lifecycle and episode independent. No remaining A5.2 contract or implementation finding was identified.

- `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a5.2-review/exact-head-target` — exit 0; 51 test groups, 357 passed, 0 failed, 0 ignored. Log: `.artifacts/a5.2-review/exact-head-target/a5.2-review-fix-full-suite.log`; SHA-256 `45c46c5bdcba5d5c0d1c6685c69e56781b5929fb9ab737f36266653367af55db`.
- `rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/identity.rs crates/careops-core/src/lib.rs crates/careops-core/tests/relationship_contract_tests.rs crates/careops-ed/tests/identity_adapter_tests.rs` — exit 0.
- `git diff --check` — exit 0.

This is bounded synthetic integration acceptance on a fresh-context coordinator review, not a separate human reviewer or hosted CI result.

## Review boundary

A5.2's bounded synthetic integration gate is satisfied; the plan checkbox and
derived task catalog still need synchronization. A5.3 fetal-to-post-birth
mapping, split destinations and duplicate birth-message handling remain outside
this packet. No clinical, operational, stable-public-API, release,
external-persistence or hosted-CI qualification is claimed. The full track
remains in progress through A5.3, A5.4, A6 and A7.
