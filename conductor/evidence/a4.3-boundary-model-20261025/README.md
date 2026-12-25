# A4.3 — minimal ward/community boundary model

Status: A4.3 accepted for bounded synthetic boundary behavior at CareOps commit
`c30c0e6f8fb150cba88a19e7d5727112354446f9`. The reviewed
[boundary contract](../../design/ward-community-boundary-contract-20261025.md)
is a deterministic synthetic fixture over the A4.2 transfer book, not a clinical
or operational model.

## Behavior

`simulate_ward_community_boundary` takes clinical readiness, destination
availability, transport delay and observation horizon as separate inputs. It
records Request/Offer at readiness, reserves no earlier than both readiness and
place availability, and creates no reservation or departure when no destination
is available by the horizon. Actual departure and arrival are distinct events.
Origin responsibility and occupancy remain through travel until handover.

The result reports readiness, observed departure/arrival/handover, transfer state
at the horizon, location/accountability/resource state, ready-to-departure
boarding ticks, and origin occupancy ticks through handover or the horizon as
separate values. A patient can therefore be clinically ready while boarding for
a destination, and the origin can remain occupied after departure.

## Verification

Post-commit review and verification ran in
`${PRIVATE_HOME}/.codex/worktrees/a13-policy-clocks-acceptance/careops-sim` at
exact HEAD `c30c0e6f8fb150cba88a19e7d5727112354446f9`, Rust/Cargo 1.99.1.

| Command | Result | Output SHA-256 |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core --test transfer_boundary_tests --target-dir .artifacts/a4.3-boundary-model/target` | 5 passed, 0 failed/ignored | `2546fbd9b90e2c2ef140d6b4652c8f2ad59954d83c49988f33bf51922ab658aa` |
| `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a4.3-boundary-model/target` | 342 passed, 0 failed/ignored across 49 result groups | `910313694e612fe6a68a5f1c959ea95d1e7b87677ac5a1a2ae01f6f62539e9ae` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/src/boundary.rs crates/careops-core/src/lib.rs crates/careops-core/tests/transfer_boundary_tests.rs` | exit 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Source SHA-256: `boundary.rs`
`fe9116b573f59b1d9c717c0b3d064ad94fdefab7568885cb73a6a39b2e855543`, `lib.rs`
`ce2d4bd4dbac3133fc1704b74d41f0f535dcd5c6b066a4b0d1b2db9e5717c7ee`, and
`transfer_boundary_tests.rs`
`6ac85c0c999b9e277e733d9c827e2d66f4bd3057a881be0d358fdcbd7006242c`.
Boundary-contract SHA-256: `c4960a4bea0a7302d4d7fa5e556089da84ed5a091cc45c435525e81a8dcf4805`.
The packet passed `tools/tasks.py packet-check` with no errors at its bound base.
Post-commit review verified the timing, custody, boarding and occupancy fields
against the contract, and the integrated core/ED plus formatter checks passed at
the exact commit. A4.3 is accepted for this synthetic scope; A4.4 remains the
phase review gate.

This does not claim clinical discharge eligibility, site policy, empirical
transport performance, deployment fitness or operational acceptance. A4.4 review
and A5–A7 remain open.
