# A3.4 — Conductor review and verification of A3

The raw logs listed below were local run artifacts and are absent from this checkout.
Their recorded paths, results and digests are retained.

Status: A3 accepted for the stated synthetic implementation scope at CareOps
commit `0bdcba83d307e5df71a037ab8598fe355c6641f2`, with Kairos pinned at
`44261eb5cf8275f132f63a3396903d116d701dbe`. The overall track remains in
progress. This phase review does not certify a stable Kairos public API,
operational or clinical behavior, release readiness, real staff calendars,
timezone recurrence, fairness, or prompt-grant guarantees.

## Review scope and findings

Reviewed the A3.1 coordinator contract and exact pinned Kairos readback, the
A3.2 staged single-resource allocation coordinator and lifecycle tests, and the
A3.3 staff availability ledger against the A3 plan, specification, test matrix,
product guidelines, and workflow. The Kairos submodule was clean at its recorded
pin. CareOps changed no Kairos source/pin, ED schema/default, or runtime
dependency for these A3 changes.

The review found two edge cases and corrected them before phase acceptance:

1. Staff release deleted its interval, permitting a retroactive assignment to
   overlap elapsed work. Release now retains the elapsed half-open interval and
   truncates only the future portion. Tests cover rejected backdated overlap and
   an adjacent next assignment.
2. Handover after a protected phase had ended still validated the expired
   barrier against the replacement interval. Handover now carries only
   unexpired escort/procedure barriers, with a regression case.
3. Owner loss while an acquisition command had no bound request handle left the
   coordinator in `Submitting`/`CancelOnSubmit`. Owner-loss reconciliation now
   settles these unbound claims; tests cover direct owner loss and cancel before
   submission.

A3.1 remains a CareOps contract/readback, not a Kairos maintainer signature.
A3.2 remains a labelled staged fallback; the coordinator exposes partial holds,
uses an exclusive operation deadline and explicit acknowledgement barriers,
but makes no atomic-grant or fairness claim. A3.3 uses absolute simulation ticks
and explicit windows; it does not resolve local-time recurrence or clinical
policy. These boundaries match the recorded A3 decision and keep A3 acceptance
separate from A7 cross-consumer qualification.

## Exact-head verification

Executed from `${PRIVATE_HOME}/.codex/worktrees/a13-policy-clocks-acceptance/careops-sim`
on commit `0bdcba83d307e5df71a037ab8598fe355c6641f2`, using Rust/Cargo 1.99.1
and the Kairos parent pin above.

| Command | Result | Evidence |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core --test staff_availability_tests --target-dir .artifacts/a3.4-staff-review/target` | 12 passed, 0 failed/ignored | staff tests (`.artifacts/a3.4-staff-review/final-staff-tests.log`), SHA-256 `85f207626bbc60904eb937275e97d6fec54ccd7cd311a2b211ff1b8dc89548ed` |
| `rustup run 1.99.1 cargo test --locked -p careops-core allocation::tests --target-dir .artifacts/a3.4-staff-review/target` | 12 passed, 0 failed/ignored | allocation tests (`.artifacts/a3.4-staff-review/final-allocation-tests.log`), SHA-256 `6ac5bde2a7497f6b9e7116b5489614076259f62f38b5713bfa0454cc705f8890` |
| `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a3.4-staff-review/target` | 322 passed, 0 failed/ignored across 46 result groups | combined log (`.artifacts/a3.4-staff-review/final-core-ed-tests.log`), SHA-256 `611d1e6e7cff47fc69f4f04c6b53938474698dc1ee262a8f8c74921ea9cb17a7` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/allocation.rs crates/careops-core/src/staffing.rs crates/careops-core/src/lib.rs crates/careops-core/tests/staff_availability_tests.rs` | exit 0 | formatter log (`.artifacts/a3.4-staff-review/final-rustfmt.log`) |
| `git diff --check` | exit 0 | diff log (`.artifacts/a3.4-staff-review/final-diff-check.log`) |

A3.1 source-readback hashes and A3.2/A3.3 implementation evidence are retained
in their milestone receipts. Final source hashes at this review head: `allocation.rs`
`6d6e6563ff1fc9dc846ae2deca8fb4d72d02dfb9bf18d7dee0e991cd99c8eeb1`,
`staffing.rs` `270f0b99c4025eb98b242b0b150e30c6159e870c909afd020fa4098a5958eaf4`,
`lib.rs` `621e0ac181e862302680bea7f30ee4f4f050f2113bab979be02d692993d20f59`, and
`staff_availability_tests.rs`
`65efa26ec607a76b1b51d1fd7bd8218ea6a0ab0c3ff3403e3b2b17542e9a9505`.

## Review decision and remaining work

A3.1–A3.3 meet their bounded synthetic acceptance criteria after the corrections
above; A3.4 is accepted. The implementation tests do not establish deployment
fitness or stable upstream APIs. A4.1 transfer-state and conservation oracles
are next; A4–A7 and the overall track remain open.

Repository-wide context integrity still reports seven missing ignored logs
referenced by previously accepted A1/A2 evidence in this clean worktree. The A3
packet checks, exact-head commands, and source/hash readbacks passed; unrelated
historical evidence files were not edited or reconstructed.
