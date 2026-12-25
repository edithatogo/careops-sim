# Implementation Plan: Repository status reconciliation and Kairos upgrade

## R0 — Status Registry Alignment

- [x] R0.1 Reconcile `conductor/tracks.md` to reflect full completion `[x]` of `generic_ed_delivery_20260925` (E0–E8) and `ed_parameter_evidence_20260927` (P0–P5)
- [x] R0.2 Reconcile `conductor/index.md` status table and milestone links to match accepted evidence
- [x] R0.3 Verify context integrity via `python3 tools/context.py check`
- [x] R0.4 Phase verification and checkpoint (Refer to workflow.md)

## R1 — Harness Environment & Tooling Verification

- [x] R1.1 Audit harness virtualenv `.artifacts/ci/harness-venv` and ensure `jsonschema` is resolved in default test runners
- [x] R1.2 Run full Python regression test suite (`tests/test_*.py`) with harness environment
- [x] R1.3 Confirm `python3 tools/tasks.py check` and `python3 tools/mvp.py check` pass
- [x] R1.4 Phase verification and checkpoint (Refer to workflow.md)

## R2 — Kairos Mainline Submodule Pin Advance

- [x] R2.1 Advance `libs/kairos` submodule pin to `origin/main` (`f0d30e2`, Wave 10 / v0.4.0-alpha.1)
- [x] R2.2 Validate Rust workspace compilation (`cargo check --workspace --tests`) against upgraded Kairos crates
- [x] R2.3 Verify SimPy-parity DES resource availability (`PriorityResource`, `ConditionWait`, `Store<T>`) for subsequent clinical tracks
- [x] R2.4 Phase verification and checkpoint (Refer to workflow.md)

## R3 — Deterministic Replay & Conformance Gate

- [x] R3.1 Execute full workspace Rust test suite (`cargo test --workspace`)
- [x] R3.2 Run ED replay and macro/micro holdout fixtures to verify zero regression in output traces
- [x] R3.3 Generate and record R3 phase evidence document in `conductor/evidence/`
- [x] R3.4 Phase verification and checkpoint (Refer to workflow.md)
