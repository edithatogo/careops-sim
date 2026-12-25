# A4.1 — transfer lifecycle and conservation oracles

Status: A4.1 accepted at CareOps commit
`5bf305eb925fe47fea914dbb03c1a8b596398896` in worktree
`${PRIVATE_HOME}/.codex/worktrees/a13-policy-clocks-acceptance/careops-sim`.
This is a test-side synthetic oracle only. It does not implement a production
transfer service, versioned envelope, operation ID, retry semantics, scheduler
integration or checkpoint recovery; those belong to A4.2.

## Oracle scope

`transfer_contract_tests.rs` defines the CC-02 lifecycle from request through
handover and terminal rejection/cancellation/expiry. It checks the invariant
after each successful event and confirms invalid transitions leave state and
claims unchanged. A one-person fixture separately counts physical presence,
clinical responsibility, origin occupancy, destination reservation, destination
occupancy and transport claims. The normal lifecycle retains origin occupancy
and responsibility while the destination is reserved, through transit and
arrival; completed handover transfers responsibility and occupancy. Predeparture
rejection/cancellation/expiry releases any destination reservation while keeping
the person at and accountable to the origin. Post-departure rejection must name
a fallback and atomically move presence/responsibility while releasing transfer
claims. Deliberate double-presence and double-responsibility snapshots prove the
conservation assertions detect those violations.

This receipt does not establish network exactly-once delivery or domain-level
idempotency. The test oracle remains separate from production behavior until A4.2
connects a CareOps implementation to equivalent assertions.

## Verification

Re-executed against exact committed HEAD `5bf305eb925fe47fea914dbb03c1a8b596398896`;
Rust/Cargo 1.99.1.

| Command | Result | Output SHA-256 |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core --test transfer_contract_tests --target-dir .artifacts/a4.1-transfer-oracles/target` | 5 passed, 0 failed/ignored | `320eda54cc4bf4d8b2c1177fd90f5d61d80fee416e6933a439ac62d4463ff55f` |
| `rustup run 1.99.1 cargo test --locked -p careops-core --test contract_negative_tests --target-dir .artifacts/a4.1-transfer-oracles/target` | 12 passed, 0 failed/ignored | `0b15b5571d120a22fcbb3c0672c3ca991264714ca08bded33561141b53fcfc13` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/tests/transfer_contract_tests.rs` | exit 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Source SHA-256: `transfer_contract_tests.rs` —
`2af4890e6f16704c8697790f617f288d5d611717508fd6e49c99fc7a88d718a6`.
Existing contract-negative input SHA-256:
`2e51c1227a21f261d762a965f9cac669b188ac4c58973078c6d6e84a98894985`.
The packet at `.artifacts/packets/A4.1.transfer-conservation-oracles-20261025.json`
passed `tools/tasks.py packet-check` with `errors: []` at its bound implementation
base `c9441cea7d6e77f130eae33762ec36382bbf8bc8`. Post-commit review verified the
same source hash and reran all bound checks at accepted commit `5bf305e`.
The Conductor task catalog rebuilt and checked successfully (387 records, full
coverage/prerequisites/DAG valid). Repository-wide `tools/context.py check`
continues to report seven missing ignored logs referenced by previously accepted
A1/A2 receipts; these historical artifacts are unavailable in this worktree and
were not reconstructed. The A4 packet and its exact-head checks pass.

## Review decision

The committed oracle covers the requested CC-02 state and conservation cases,
keeps destination reservation separate from physical occupancy, holds origin
responsibility through arrival, and requires a named fallback for rejection after
departure. Invalid events leave both state and claims unchanged. Review found no
blocking contract gap in this test-only deliverable. A4.1 is accepted; A4.2 must
connect an implementation to these assertions and add envelope/idempotency and
checkpoint/restart behavior. A4.3 and the A4 phase review remain open.
