# A4.2 — versioned transfer envelopes and logical effects

Status: A4.2 accepted for bounded synthetic in-process behavior at CareOps commit
`a18d3900d2d9705820e395b662a639e0e8c59d5b`. The reviewed
contract is [transfer-envelope-contract-20261025.md](../../design/transfer-envelope-contract-20261025.md).
This implementation is a synchronous in-process `TransferBook` for one
scheduler. It provides logical idempotency while its receipt history is retained;
it does not claim network exactly-once delivery or external durable persistence.
No clinical/site policy or stable public API qualification is implied.

## Delivered behavior

The new `careops_core::transfer` API defines a version-1 serde envelope with
operation ID, per-operation message ID and sequence, simulation tick, and typed
event. It rejects unknown versions, conflicting duplicate IDs, sequence gaps,
stale unknown messages, tick regression, invalid transitions, and missing
fallbacks without committing state. Exact retries return `Duplicate` without
reapplying effects.

The transfer book keeps person/episode identity, physical location,
accountability, origin occupancy, destination reservation/occupancy and transport
claims in separate fields. Cancellation after reservation releases the
reservation but retains origin occupancy and accountability. Reservation expiry
uses an inclusive deadline: predeparture expiry leaves the person at origin;
expiry at/after arrival or before handover moves to the named fallback and
releases transfer claims. Missing fallback leaves the book unchanged.

JSON snapshots retain the book schema, records, sequence/tick cursors and every
applied envelope. Restore replays each operation's message history, validates
state/resource invariants and compares the reconstructed records before returning
a book. Duplicate recognition survives a successful round trip.

## Verification

Post-commit review and verification ran in
`${PRIVATE_HOME}/.codex/worktrees/a13-policy-clocks-acceptance/careops-sim` at
exact HEAD `a18d3900d2d9705820e395b662a639e0e8c59d5b`; Rust/Cargo 1.99.1.

| Command | Result | Output SHA-256 |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core --test transfer_registry_tests --target-dir .artifacts/a4.2-transfer-envelope-implementation/target` | 10 passed, 0 failed/ignored | `e7ef6605d0d24c10f3ed0e97cbf7513bb1d689e8b6b610ab48406f79131cc9ef` |
| `rustup run 1.99.1 cargo test --locked -p careops-core --test transfer_contract_tests --target-dir .artifacts/a4.2-transfer-envelope-implementation/target` | 5 passed, 0 failed/ignored | `7d8d73d11ead431172be940b1944b3adab5cdddb4b30b7e9e17abdcebb839d50` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/transfer.rs crates/careops-core/src/lib.rs crates/careops-core/tests/transfer_registry_tests.rs` | exit 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Source SHA-256: `transfer.rs` `4b2dc537c0ca23b61d003bcb1d1f9d1c83215544670a908d5462ddb37f372455`;
`lib.rs` `10793970cd7673c1e02102b3df724b15f7f0e18ff78c6807bc26170262842778`;
`transfer_registry_tests.rs` `eb1a7b4f82a5a6c87be626b86f724cf3d838ce4b0641290ccd16dd04aee2f8d5`.
The bound contract SHA-256 is `280f1504d2381af97ee07b8def9ec2512e454466032fb4a1fdde5354cfa80028`.
The packet passed `tools/tasks.py packet-check` with `errors: []` at the bound base.

The suite exercises full lifecycle ownership, exact duplicate and delayed-message
handling, conflicts/gaps/tick regression, cancellation after reservation,
inclusive expiry-at-arrival, predeparture expiry, explicit and absent fallback,
and checkpoint/restore. Post-commit review found one deadline tie issue with a
fallback supplied on a rejection event; the fix at `a18d390` forwards that
fallback into expiry resolution, and all bound tests were rerun at the exact
commit. A4.2 is accepted for this synthetic implementation scope. It does not
establish a network transport protocol,
concurrency safety beyond one `&mut` scheduler owner, ED runtime parity, or
operational/clinical acceptance. A4.3 and A4.4 remain open.
