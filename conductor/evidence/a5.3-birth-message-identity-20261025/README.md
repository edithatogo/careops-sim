# A5.3 birth message identity receipt

Status: **Accepted for bounded synthetic CareOps identity and transfer behavior at `7d311e2`.**

Implementation: `7d311e28fe9079cde3f7cc0ff9ab1219eb9537cc` (`feat(core): add durable birth message identity`). The frozen contract is [birth message and post-birth identity](../../design/birth-message-identity-contract-20261025.md). A5.2's identity registry now accepts typed caller-supplied birth-message IDs, rejects reused IDs before mutation, persists message identity in schema-v2 birth history, and reads legacy schema-v1 snapshots. Existing `record_birth` remains available without a message receipt.

A multiple-birth integration test opens independent infant episodes and completes separate transfer operations to generic service destinations. Destination choice remains in the transfer layer. Source inspection found no fetal identity/entity/state model in CareOps Core or a birthing simulator in this repository; conditional fetal-to-post-birth mapping is therefore recorded as not modeled here, with a future model requiring its own contract. No Kairos source, maternal terminology, clinical destination policy or birthing workflow was added.

## Review and exact-head verification

Coordinator review of the 275-line source/test change against the frozen contract found no remaining implementation findings. The exact committed head was verified using Python 3.15.1 for receipt capture and Rust 1.99.1:

- `rustup run 1.99.1 cargo test --locked -p careops-core --test birth_delivery_contract_tests --target-dir .artifacts/a5.3-birth/target` — exit 0; 5 passed, 0 failed, 0 ignored. Output SHA-256: `b819a551d71defc69776e71daa0c819f27cf4ee1c981a84e98b35c0e36d5606d`.
- `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a5.3-birth/target` — exit 0; 52 test groups, 362 passed, 0 failed, 0 ignored. Output SHA-256: `1f2fc3fd186b312134992b0965f4560c3fbb8c138a61e4b875b337cd01f81ee3`.
- `rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/identity.rs crates/careops-core/src/lib.rs crates/careops-core/tests/birth_delivery_contract_tests.rs` — exit 0; empty output SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
- `git diff --check` — exit 0; empty output SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
- Structured command receipt: `.artifacts/a5.3-birth/result.json`; SHA-256 `d309098113c02c3757b85f9dd38b62b3546a589181c9fa279f5e1085a16deec6`.

## Acceptance boundary

Acceptance covers synthetic message identity, snapshot compatibility, independent people/episodes and separate generic transfer destinations. It does not establish a fetal mapping, clinical policy, operational workflow, hosted CI, stable public API, release readiness or birthing-service qualification. The A5 phase still requires A5.4 review; A6 and A7 remain open.
