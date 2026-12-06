# A4.4 — Conductor review and verification of A4

Status: A4 accepted for the bounded synthetic transfer and ward/community
boundary scope at CareOps source HEAD
`307c6d5860840636b46cf2969a62c0770019b071`. The overall track remains in
progress; A5–A7 remain open.

## Review decision

Reviewed the A4.1 lifecycle/conservation oracle, A4.2 versioned in-process
`TransferBook`, and A4.3 deterministic ward/community fixture against the A4
plan, test matrix, CC-02 transfer contract and boundary contract. The three
receipts agree on a single-scheduler ownership model: origin occupancy and
accountability persist through transit until handover; destination reservation
is distinct from occupancy; invalid transitions preserve state and claims;
logical duplicate messages do not reapply effects while their receipt history
is retained. The boundary fixture keeps readiness, destination availability,
departure, arrival, boarding and occupancy durations distinct.

No blocking gap was found for the declared synthetic scope. The A4.1 oracle is
test-side; A4.2 is synchronous and in-process, with no network exactly-once or
external durable-store claim; A4.3 is a deterministic fixture, not a clinical
discharge, site-eligibility or observed-transport model. Cross-operation person
uniqueness, distributed concurrency, production workflow, stable public API,
clinical/site policy, empirical validity and operational/release acceptance
remain unverified or outside A4. These limits do not block the bounded phase
criteria and remain gates for later consumers and A7.

## Exact-head verification

Executed in
`${PRIVATE_HOME}/.codex/worktrees/a13-policy-clocks-acceptance/careops-sim`
at exact HEAD `307c6d5860840636b46cf2969a62c0770019b071`. Toolchain: Rust/Cargo
1.99.1; the selected repository Python runtime was Python 3.15.1.

| Command | Result | Output SHA-256 |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a4.4-phase-review/target` | 342 passed, 0 failed/ignored across 49 result groups; includes the A4.1–A4.3 tests and ED compatibility suite | `9afd7fc998332959725d8b5017b8ee7860d1acd440f9c0e29895564c50b7f192` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/transfer.rs crates/careops-core/src/boundary.rs crates/careops-core/src/lib.rs crates/careops-core/tests/transfer_contract_tests.rs crates/careops-core/tests/transfer_registry_tests.rs crates/careops-core/tests/transfer_boundary_tests.rs` | exit 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `git diff --check` | exit 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Logs are retained under `.artifacts/a4.4-phase-review/`. Final source SHA-256:
`transfer.rs` `4b2dc537c0ca23b61d003bcb1d1f9d1c83215544670a908d5462ddb37f372455`,
`boundary.rs` `fe9116b573f59b1d9c717c0b3d064ad94fdefab7568885cb73a6a39b2e855543`,
`lib.rs` `ce2d4bd4dbac3133fc1704b74d41f0f535dcd5c6b066a4b0d1b2db9e5717c7ee`,
`transfer_contract_tests.rs`
`2af4890e6f16704c8697790f617f288d5d611717508fd6e49c99fc7a88d718a6`,
`transfer_registry_tests.rs`
`eb1a7b4f82a5a6c87be626b86f724cf3d838ce4b0641290ccd16dd04aee2f8d5`, and
`transfer_boundary_tests.rs`
`6ac85c0c999b9e277e733d9c827e2d66f4bd3057a881be0d358fdcbd7006242c`.
The component receipts retain the reviewed contract hashes and milestone
specific test evidence: [A4.1](../a4.1-transfer-oracles-20261025/README.md),
[A4.2](../a4.2-transfer-envelopes-20261025/README.md), and
[A4.3](../a4.3-boundary-model-20261025/README.md).

`tools/tasks.py check` passed after the A4.3 registry update (387 task records,
full coverage, prerequisites and DAG valid). Repository-wide
`tools/context.py check` still reports seven unavailable ignored logs referenced
by earlier accepted A1/A2 receipts; those historical files were not recreated.
This context-integrity limitation is unrelated to the A4 source checks above.

## Acceptance

A4.1–A4.3 meet their bounded plan criteria with their stated limitations. A4.4
accepts the A4 phase for synthetic transfer ownership and boundary behavior.
The track remains in progress; A5 relationship semantics, A6 ED composition,
A7 two-consumer evaluation, and their phase reviews remain open.
